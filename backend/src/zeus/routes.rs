// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    response::{
        sse::{Event, KeepAlive, Sse},
        Json,
    },
    routing::{get, post},
    Extension, Router,
};
use serde::Deserialize;
use std::convert::Infallible;

use crate::error::{AppError, Result};
use crate::middleware::cluster::ClusterContext;
use crate::routes::cluster_opt;
use crate::services::auth_service::Claims;
use crate::zeus::actions::ActionPipeline;
use crate::zeus::agents::routing_preview;
use crate::zeus::memory::MemoryStore;
use crate::zeus::orchestrator::ZeusOrchestrator;
use crate::zeus::providers;
use crate::zeus::registry::ProviderRegistry;
use crate::zeus::types::{
    CreateProviderRequest, UpdateProviderRequest, ZeusAskRequest, ZeusAgentId,
};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct StreamQuery {
    pub question: String,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub agent_id: Option<String>,
    #[serde(default)]
    pub vm_id: Option<String>,
    #[serde(default)]
    pub incident_id: Option<String>,
}

pub fn zeus_routes() -> Router<AppState> {
    Router::new()
        .route("/ask", post(zeus_ask))
        .route("/ask/stream", get(zeus_ask_stream))
        .route("/sessions", get(list_sessions))
        .route("/sessions/{id}/messages", get(list_messages))
        .route("/actions", get(list_actions))
        .route("/actions/{id}/approve", post(approve_action))
        .route("/actions/{id}/reject", post(reject_action))
        .route("/agents", get(list_agents))
        .route("/routing", get(routing_rules))
        .route("/providers", get(list_providers).post(create_provider))
        .route(
            "/providers/{id}",
            get(get_provider)
                .put(update_provider)
                .delete(delete_provider),
        )
        .route("/providers/{id}/test", post(test_provider))
        .route("/models", get(list_models))
}

async fn zeus_ask(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Json(body): Json<ZeusAskRequest>,
) -> Result<Json<crate::zeus::types::ZeusAskResponse>> {
    let resp = ZeusOrchestrator::ask(
        &state,
        &state.config,
        cluster_opt(&cluster),
        &claims.sub,
        body,
    )
    .await?;
    Ok(Json(resp))
}

async fn zeus_ask_stream(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl futures_util::Stream<Item = std::result::Result<Event, Infallible>>>> {
    let req = ZeusAskRequest {
        question: q.question.clone(),
        session_id: q.session_id,
        agent_id: q.agent_id,
        vm_id: q.vm_id,
        incident_id: q.incident_id,
        context: None,
    };

    let full = ZeusOrchestrator::ask(
        &state,
        &state.config,
        cluster_opt(&cluster),
        &claims.sub,
        req,
    )
    .await?;

    let narrative = full
        .copilot
        .narrative
        .clone()
        .unwrap_or_else(|| "Analysis complete.".to_string());

    let stream = async_stream::stream! {
        yield Ok(Event::default().event("start").data(
            serde_json::json!({
                "sessionId": full.session_id,
                "agentId": full.agent_id,
            }).to_string()
        ));

        for word in narrative.split_inclusive(' ') {
            yield Ok(Event::default().event("token").data(word.to_string()));
        }

        yield Ok(Event::default().event("done").data(
            serde_json::json!({
                "sessionId": full.session_id,
                "copilot": full.copilot,
                "proposedActions": full.proposed_actions,
            }).to_string()
        ));
    };

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

async fn list_sessions(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<crate::zeus::types::ZeusSessionRow>>> {
    let sessions = MemoryStore::list_sessions(&state.db, &claims.sub).await?;
    Ok(Json(sessions))
}

async fn list_messages(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Vec<crate::zeus::types::ZeusMessageRow>>> {
    MemoryStore::get_session(&state.db, &claims.sub, &id).await?;
    let messages = MemoryStore::list_messages(&state.db, &id).await?;
    Ok(Json(messages))
}

async fn list_actions(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<crate::zeus::types::ZeusActionRow>>> {
    let actions = ActionPipeline::list_pending(&state.db, &claims.sub).await?;
    Ok(Json(actions))
}

async fn approve_action(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<crate::zeus::types::ZeusActionRow>> {
    let action = ActionPipeline::approve_and_execute(&state, &claims, &cluster, &id).await?;
    Ok(Json(action))
}

async fn reject_action(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<crate::zeus::types::ZeusActionRow>> {
    let action = ActionPipeline::reject(&state.db, &claims.sub, &id).await?;
    Ok(Json(action))
}

async fn list_agents() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "agents": ZeusAgentId::all_selectable()
    }))
}

async fn routing_rules() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "rules": routing_preview()
    }))
}

async fn list_providers(
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::zeus::types::ZeusProviderRow>>> {
    let mut providers =
        ProviderRegistry::list_providers(&state.db, &state.config.jwt_secret).await?;
    for p in &mut providers {
        if p.enabled {
            if let Ok(config) =
                ProviderRegistry::get_provider_config(&state.db, &p.id, &state.config.jwt_secret)
                    .await
            {
                if let Ok(health) = providers::health_check(&config).await {
                    p.health = Some(health.status);
                }
            }
        }
    }
    Ok(Json(providers))
}

async fn get_provider(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::zeus::types::ZeusProviderRow>> {
    let provider =
        ProviderRegistry::get_provider(&state.db, &id, &state.config.jwt_secret).await?;
    Ok(Json(provider))
}

async fn create_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<CreateProviderRequest>,
) -> Result<Json<crate::zeus::types::ZeusProviderRow>> {
    if !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden("Admin role required".into()));
    }
    let provider = ProviderRegistry::create_provider(
        &state.db,
        &state.config,
        &claims.sub,
        body,
    )
    .await?;
    Ok(Json(provider))
}

async fn update_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(body): Json<UpdateProviderRequest>,
) -> Result<Json<crate::zeus::types::ZeusProviderRow>> {
    if !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden("Admin role required".into()));
    }
    let provider =
        ProviderRegistry::update_provider(&state.db, &state.config, &id, body).await?;
    Ok(Json(provider))
}

async fn delete_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    if !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden("Admin role required".into()));
    }
    ProviderRegistry::delete_provider(&state.db, &id).await?;
    Ok(Json(serde_json::json!({ "deleted": id })))
}

async fn test_provider(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<crate::zeus::types::ProviderHealth>> {
    if !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden("Admin role required".into()));
    }
    let config =
        ProviderRegistry::get_provider_config(&state.db, &id, &state.config.jwt_secret).await?;
    let health = providers::health_check(&config).await?;
    Ok(Json(health))
}

async fn list_models(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<crate::zeus::types::ZeusModelRow>>> {
    let provider_id = params.get("provider_id").map(|s| s.as_str());
    let models = ProviderRegistry::list_models(&state.db, provider_id).await?;
    Ok(Json(models))
}
