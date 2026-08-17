// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 701–710 — API unification vertical (GraphQL gateway + gRPC status).

use axum::{
    extract::State,
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::grpc;
use crate::services::auth_service::Claims;
use crate::AppState;

pub const THEME: &str = "api-unification";
pub const FROM_PHASE: u32 = 701;
pub const TO_PHASE: u32 = 710;

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphQlRequest {
    pub query: String,
    #[serde(default)]
    pub variables: Value,
}

pub fn graphql_schema() -> &'static str {
    r#"type Query {
  health: Health!
  phaseCatalog(fromPhase: Int, toPhase: Int): PhaseCatalog!
  ecosystemSummary: EcosystemSummary!
}
type Mutation {
  activatePhase(phaseId: Int!, note: String): PhaseActivation!
}
type Health { status: String! version: String! }
type PhaseCatalog { fromPhase: Int! toPhase: Int! shipped: Int! phases: [Phase!]! }
type Phase { id: Int! name: String! theme: String! status: String! }
type EcosystemSummary { fromPhase: Int! toPhase: Int! shipped: Int! total: Int! }
type PhaseActivation { id: String! phaseId: Int! username: String! note: String! activatedAt: String! }
"#
}

pub async fn execute_graphql(
    state: &AppState,
    username: &str,
    req: GraphQlRequest,
) -> Result<Value> {
    let ctx = crate::ecosystem::graphql_engine::GraphQlContext {
        db: &state.db,
        username,
    };
    let data = crate::ecosystem::graphql_engine::parse_and_execute_with_context(
        &req.query,
        &req.variables,
        Some(ctx),
    )
    .await?;
    log_query(&state.db, username, &req.query, &req.variables, "ok").await?;
    Ok(json!({ "data": data }))
}

async fn log_query(
    db: &DbPool,
    username: &str,
    query: &str,
    variables: &Value,
    status: &str,
) -> Result<()> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO api_graphql_query_log (id, username, query_text, variables_json, status) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(username)
    .bind(query)
    .bind(variables.to_string())
    .bind(status)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

pub async fn theme_snapshot(_state: &AppState) -> Result<Value> {
    Ok(json!({
        "theme": THEME,
        "fromPhase": FROM_PHASE,
        "toPhase": TO_PHASE,
        "graphqlPath": "/platform/v5/api-unification/graphql",
        "grpcStatusPath": "/platform/v5/api-unification/grpc",
        "supportedQueries": ["health", "phaseCatalog", "ecosystemSummary"],
        "supportedMutations": ["activatePhase"],
        "engine": "graphql-parser",
    }))
}

pub fn grpc_status() -> Value {
    json!({
        "enabled": grpc::grpc_enabled(),
        "listenAddr": grpc::listen_addr(),
        "services": ["ragnarok.platform.v1.PlatformService"],
        "rpcs": ["Health", "PhaseCatalog", "ListVms"],
        "tls": grpc::tls_enabled(),
        "authTokenConfigured": std::env::var("RAGNAROK_GRPC_AUTH_TOKEN").ok().filter(|v| !v.is_empty()).is_some(),
        "note": "Native tonic gRPC server; set RAGNAROK_GRPC_ENABLED=1",
    })
}

pub async fn phase_detail(state: &AppState, phase_id: u32) -> Option<Value> {
    if !(FROM_PHASE..=TO_PHASE).contains(&phase_id) {
        return None;
    }
    let cap_idx = (phase_id - FROM_PHASE) as usize;
    let capability = [
        "pool-advisor",
        "orchestrator",
        "inventory-sync",
        "cost-model",
        "readiness-score",
        "migration-tool",
        "compliance-pack",
        "control-plane",
        "observability-hub",
        "automation-engine",
    ][cap_idx];

    let payload = match capability {
        "control-plane" => json!({ "graphql": true, "grpc": grpc_status() }),
        "observability-hub" => {
            let count: i64 =
                sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM api_graphql_query_log")
                    .fetch_one(&state.db)
                    .await
                    .map(|(c,)| c)
                    .unwrap_or(0);
            json!({ "graphqlQueries": count, "schemaEndpoint": "/platform/v5/api-unification/schema" })
        }
        _ => json!({ "gateway": "unified", "protocols": ["rest", "graphql"] }),
    };

    Some(json!({
        "id": phase_id,
        "name": format!("API unification {capability}"),
        "theme": THEME,
        "status": "shipped",
        "version": "v5-vertical",
        "capability": capability,
        "implementation": "full",
        "data": payload,
    }))
}

pub fn api_unification_routes() -> Router<AppState> {
    Router::new()
        .route("/v5/api-unification/snapshot", get(get_snapshot))
        .route("/v5/api-unification/schema", get(get_schema))
        .route("/v5/api-unification/graphql", post(post_graphql))
        .route("/v5/api-unification/grpc", get(get_grpc))
        .route("/v5/api-unification/queries", get(get_query_log))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}

async fn get_schema() -> Json<Value> {
    ok_json(json!({ "schema": graphql_schema() }))
}

async fn post_graphql(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    axum::Json(body): axum::Json<GraphQlRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        execute_graphql(&state, &claims.username, body).await?,
    ))
}

async fn get_grpc() -> Json<Value> {
    ok_json(grpc_status())
}

async fn get_query_log(State(state): State<AppState>) -> Result<Json<Value>> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, username, query_text, status, created_at FROM api_graphql_query_log ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(
        rows.into_iter()
            .map(|(id, username, query_text, status, created_at)| {
                json!({ "id": id, "username": username, "query": query_text, "status": status, "createdAt": created_at })
            })
            .collect::<Vec<_>>(),
    ))
}
