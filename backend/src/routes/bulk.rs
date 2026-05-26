// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{extract::State, Extension, Json};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::middleware::cluster::ClusterContext;
use crate::routes::parse_vm_id_for_claims;
use crate::services::auth_service::Claims;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct BulkActionRequest {
    pub vm_ids: Vec<String>,
    pub action: String, // "start", "stop", "restart", "delete", "migrate"
    pub force: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct BulkActionResult {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub results: Vec<BulkItemResult>,
}

#[derive(Debug, Serialize)]
pub struct BulkItemResult {
    pub vm_id: String,
    pub success: bool,
    pub message: String,
}

/// Execute an action on multiple VMs in parallel.
pub async fn bulk_vm_action(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Json(payload): Json<BulkActionRequest>,
) -> Result<Json<BulkActionResult>, AppError> {
    let action = payload.action.as_str();

    // Validate the action up front
    match action {
        "start" | "stop" | "restart" | "delete" | "migrate" => {}
        other => {
            return Err(AppError::ValidationError(format!(
                "Unknown bulk action '{}'. Must be one of: start, stop, restart, delete, migrate",
                other
            )));
        }
    }

    if action == "delete" {
        crate::middleware::check_permission(&claims, crate::middleware::Permission::VmDelete)?;
    }

    if payload.vm_ids.is_empty() {
        return Err(AppError::ValidationError(
            "vm_ids must not be empty".to_string(),
        ));
    }

    if payload.vm_ids.len() > 100 {
        return Err(AppError::ValidationError(
            "Bulk actions are limited to 100 VMs per request".to_string(),
        ));
    }

    let force = payload.force.unwrap_or(false);
    let default_ns = state.config.default_namespace.clone();
    let cluster_id = cluster.0.clone();
    let claims = claims.clone();

    // Build futures for each VM
    let futures: Vec<_> = payload
        .vm_ids
        .iter()
        .map(|vm_id| {
            let state = state.clone();
            let vm_id = vm_id.clone();
            let default_ns = default_ns.clone();
            let action = action.to_string();
            let cluster_id = cluster_id.clone();
            let claims = claims.clone();

            async move {
                let result = execute_single_action(
                    &state,
                    cluster_id.as_deref(),
                    &vm_id,
                    &action,
                    force,
                    &default_ns,
                    &claims,
                )
                .await;
                match result {
                    Ok(msg) => BulkItemResult {
                        vm_id,
                        success: true,
                        message: msg,
                    },
                    Err(e) => BulkItemResult {
                        vm_id,
                        success: false,
                        message: format!("{}", e),
                    },
                }
            }
        })
        .collect();

    let results = futures_util::future::join_all(futures).await;

    let total = results.len();
    let succeeded = results.iter().filter(|r| r.success).count();
    let failed = total - succeeded;

    Ok(Json(BulkActionResult {
        total,
        succeeded,
        failed,
        results,
    }))
}

/// Execute a single VM action, returning a success message or an error.
async fn execute_single_action(
    state: &AppState,
    cluster_id: Option<&str>,
    vm_id: &str,
    action: &str,
    force: bool,
    default_ns: &str,
    claims: &Claims,
) -> Result<String, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(vm_id, default_ns, claims)?;

    match action {
        "start" => {
            state
                .vm_service
                .start_vm(cluster_id, &namespace, &name)
                .await?;
            Ok(format!("VM {} started", name))
        }
        "stop" => {
            state
                .vm_service
                .stop_vm(cluster_id, &namespace, &name, force)
                .await?;
            Ok(format!("VM {} stopped", name))
        }
        "restart" => {
            state
                .vm_service
                .restart_vm(cluster_id, &namespace, &name)
                .await?;
            Ok(format!("VM {} restarted", name))
        }
        "delete" => {
            state
                .vm_service
                .delete_vm(cluster_id, &namespace, &name)
                .await?;
            Ok(format!("VM {} deleted", name))
        }
        "migrate" => {
            state
                .migration_service
                .migrate_vm(cluster_id, &namespace, &name)
                .await?;
            Ok(format!("VM {} migration initiated", name))
        }
        _ => Err(AppError::ValidationError(format!(
            "Unknown action '{}'",
            action
        ))),
    }
}
