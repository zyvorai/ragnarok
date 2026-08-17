// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Trust domains and confidential audit API.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde::Deserialize;

use crate::confidential::governance::{
    append_audit, create_trust_domain, delete_trust_domain, list_audit, list_trust_domains,
    CreateTrustDomainRequest,
};
use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::AppState;

/// GET /governance/trust-domains
pub async fn list_trust_domains_route(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    let items = list_trust_domains(&state.db).await?;
    Ok(Json(serde_json::json!({ "success": true, "data": items })))
}

/// POST /governance/trust-domains
pub async fn create_trust_domain_route(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<CreateTrustDomainRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let td = create_trust_domain(&state.db, body).await?;
    let _ = append_audit(
        &state.db,
        "trust_domain.created",
        &claims.username,
        "trust_domain",
        &td.id,
        &td.name,
    )
    .await;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "success": true, "data": td })),
    ))
}

/// DELETE /governance/trust-domains/{id}
pub async fn delete_trust_domain_route(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    delete_trust_domain(&state.db, &id).await?;
    let _ = append_audit(
        &state.db,
        "trust_domain.deleted",
        &claims.username,
        "trust_domain",
        &id,
        "",
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct AuditQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    100
}

/// GET /governance/confidential-audit
pub async fn list_confidential_audit(
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let items = list_audit(&state.db, q.limit.min(500)).await?;
    Ok(Json(serde_json::json!({ "success": true, "data": items })))
}

#[derive(Deserialize)]
pub struct ExportQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub format: Option<String>,
}

/// GET /governance/confidential-audit/export — NDJSON or JSON for SIEM
pub async fn export_confidential_audit(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<ExportQuery>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    if !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden(
            "admin role required for audit export".into(),
        ));
    }
    let items = list_audit(&state.db, q.limit.min(10_000)).await?;
    let ndjson = q
        .format
        .as_deref()
        .map(|f| f.eq_ignore_ascii_case("ndjson"))
        .unwrap_or(false);
    if ndjson {
        let body: String = items
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .collect::<Vec<_>>()
            .join("\n");
        return Ok((
            StatusCode::OK,
            Json(serde_json::json!({
                "success": true,
                "format": "ndjson",
                "exportedBy": claims.username,
                "body": body,
                "count": items.len()
            })),
        ));
    }
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "success": true,
            "format": "json",
            "exportedBy": claims.username,
            "data": items,
            "count": items.len()
        })),
    ))
}
