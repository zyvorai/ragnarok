// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Push endpoints for the GuestKit `zyvor-guest-agent` binary (register/heartbeat/report),
//! plus human-facing state and remediation-request routes for the frontend.
//!
//! The `/api/v1/guest-agents/*` route paths and request/response shapes are dictated by
//! the shipped agent binary (`guestkit/src/agent/transport/zeus_push.rs`) and must not
//! change independently of it -- see `services/guestkit_agent_service.rs` for detail.
//! These routes are registered in the `public` router group in `main.rs` (no JWT):
//! `register` checks a configured bootstrap token itself; `heartbeat`/`report` are
//! unauthenticated beyond knowing an unguessable `agent_id`, matching upstream exactly.

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Json, Response},
    Extension,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::{AppError, Result};
use crate::middleware::permissions::{check_permission, Permission};
use crate::services::auth_service::Claims;
use crate::services::guestkit_agent_service::GuestkitAgentService;
use crate::AppState;

fn envelope(data: Value) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

// ── Push routes (public) ──

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub hostname: String,
    pub agent_version: String,
    #[serde(default)]
    pub bootstrap_token: Option<String>,
    #[serde(default)]
    pub namespace: Option<String>,
    #[serde(default)]
    pub vm_name: Option<String>,
}

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<Value>> {
    GuestkitAgentService::check_bootstrap_token(&state.config, body.bootstrap_token.as_deref())?;
    let svc = GuestkitAgentService::new(state.db.clone());
    let agent_id = svc
        .register(
            &body.hostname,
            &body.agent_version,
            body.namespace.as_deref(),
            body.vm_name.as_deref(),
        )
        .await?;
    Ok(envelope(json!({ "agent_id": agent_id })))
}

pub async fn bootstrap_info(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "success": true,
        "data": {
            "token_required": state.config.guestkit_bootstrap_token.is_some(),
            // mTLS bootstrap is out of v1 scope -- agent falls back to plain push, matching
            // its own soft-fail handling when `/bootstrap` 404s.
            "mtls_ready": false,
            "mtls_push_url": Value::Null,
            "register_path": "/api/v1/guest-agents/register",
            "bootstrap_path": "/api/v1/guest-agents/bootstrap",
            "protocol_version": "1.2",
        }
    }))
}

pub async fn heartbeat(
    State(state): State<AppState>,
    Path(agent_id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>> {
    let svc = GuestkitAgentService::new(state.db.clone());
    svc.store_heartbeat(&agent_id, &body).await?;

    if let Some((namespace, vm_name, _)) = svc.agent_vm(&agent_id).await? {
        if let Some(hb) = body.get("heartbeat") {
            let status_patch = json!({
                "connected": true,
                "agentState": hb.get("agent_state"),
                "lastHeartbeat": hb.get("timestamp"),
                "pendingReboot": hb.get("pending_reboot"),
                "migrationReady": hb.get("migration_ready"),
                "fsFrozen": hb.get("fs_frozen"),
                "version": hb.get("agent_version"),
            });
            if let Ok(client) = state.cluster_manager.get_client(None).await {
                crate::kube::guestkit_cr::ensure_and_patch_status(
                    client,
                    &namespace,
                    &vm_name,
                    status_patch,
                )
                .await;
            }
        }
    }

    Ok(envelope(json!({ "accepted": true })))
}

pub async fn report(
    State(state): State<AppState>,
    Path(agent_id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>> {
    let svc = GuestkitAgentService::new(state.db.clone());
    svc.store_report(&agent_id, &body).await?;

    if let Some((namespace, vm_name, agent_version)) = svc.agent_vm(&agent_id).await? {
        let health = body.get("guest_health").cloned().unwrap_or(Value::Null);
        let failed_units: Vec<String> = health
            .get("critical_services")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| s.get("name").and_then(|n| n.as_str()).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let status_patch = json!({
            "installed": true,
            "connected": true,
            "version": agent_version,
            "hostname": health.get("vm_hostname"),
            "guestHealth": health.get("guest_health"),
            "healthScore": health.get("score"),
            "systemdState": health.get("systemd_state"),
            "failedUnits": failed_units,
        });
        if let Ok(client) = state.cluster_manager.get_client(None).await {
            crate::kube::guestkit_cr::ensure_and_patch_status(
                client,
                &namespace,
                &vm_name,
                status_patch,
            )
            .await;
        }
    }

    Ok(envelope(json!({ "accepted": true })))
}

/// Serves the baked-in Linux `zyvor-guest-agent` binary that every VM's cloud-init curls
/// on first boot. Public, unauthenticated -- it's just a binary, matching the plain `curl`
/// (no auth header) in the cloud-init `runcmd` that fetches it.
pub async fn agent_binary(State(state): State<AppState>) -> Response {
    match tokio::fs::read(&state.config.guestkit_agent_binary_path).await {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/octet-stream"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"zyvor-guest-agent\"",
                ),
            ],
            Body::from(bytes),
        )
            .into_response(),
        Err(e) => {
            tracing::warn!(
                "guestkit: agent binary not found at {}: {}",
                state.config.guestkit_agent_binary_path,
                e
            );
            StatusCode::NOT_FOUND.into_response()
        }
    }
}

// ── Human-facing routes (JWT auth, registered under the normal protected router) ──

pub async fn get_agent_state(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmRead)?;
    let (namespace, name) =
        crate::routes::parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let svc = GuestkitAgentService::new(state.db.clone());
    let agent_state = svc.get_state(&namespace, &name).await?;
    Ok(Json(json!(agent_state)))
}

#[derive(Debug, Deserialize)]
pub struct ActionRequestBody {
    #[serde(default)]
    pub unit_name: Option<String>,
    /// Whether a `GuestActionPolicy` requires admin approval before dispatch. The caller
    /// (frontend) supplies this today from the policy it already fetched; a future pass
    /// can move policy evaluation server-side once GuestActionPolicy CRs are in real use.
    #[serde(default)]
    pub requires_approval: bool,
}

pub async fn request_restart_unit(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(agent_id): Path<String>,
    Json(body): Json<ActionRequestBody>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmWrite)?;
    let unit_name = body
        .unit_name
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::ValidationError("unit_name is required".to_string()))?;
    let svc = GuestkitAgentService::new(state.db.clone());
    let req = svc
        .create_action_request(
            &agent_id,
            "restart_unit",
            &json!({ "unit_name": unit_name }),
            &claims.sub,
            body.requires_approval,
        )
        .await?;
    Ok(Json(json!(req)))
}

pub async fn request_support_bundle(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(agent_id): Path<String>,
    Json(body): Json<ActionRequestBody>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmWrite)?;
    let svc = GuestkitAgentService::new(state.db.clone());
    let req = svc
        .create_action_request(
            &agent_id,
            "collect_support_bundle",
            &json!({}),
            &claims.sub,
            body.requires_approval,
        )
        .await?;
    Ok(Json(json!(req)))
}

pub async fn approve_action(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmWrite)?;
    let svc = GuestkitAgentService::new(state.db.clone());
    svc.decide_action_request(&id, true, &claims.sub).await?;
    Ok(Json(json!({ "status": "approved" })))
}

pub async fn reject_action(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmWrite)?;
    let svc = GuestkitAgentService::new(state.db.clone());
    svc.decide_action_request(&id, false, &claims.sub).await?;
    Ok(Json(json!({ "status": "rejected" })))
}

pub async fn list_action_audit(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::VmRead)?;
    let svc = GuestkitAgentService::new(state.db.clone());
    let entries = svc.list_action_audit(200).await?;
    Ok(Json(json!(entries)))
}
