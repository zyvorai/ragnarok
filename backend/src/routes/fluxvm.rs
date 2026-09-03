// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! REST surface for FluxVM disposable VMs — see `crate::fluxvm` for the
//! `DisposableVm` CRD CRUD this wraps. A parallel workload type, not part
//! of the Kata/confidential-computing surface in `routes::confidential`.

use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::get,
    Extension, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::error::AppError;
use crate::fluxvm::{node_pool, workload};
use crate::middleware::cluster::ClusterContext;
use crate::routes::{cluster_opt, enforce_namespace_access, namespace_scope_from_query};
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: serde::Serialize>(data: T) -> Json<serde_json::Value> {
    Json(json!({ "success": true, "data": data }))
}

pub fn fluxvm_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/fluxvm/vms",
            get(list_disposable_vms).post(create_disposable_vm),
        )
        .route(
            "/fluxvm/vms/{namespace}/{name}",
            get(get_disposable_vm).delete(delete_disposable_vm),
        )
        .route("/fluxvm/nodes", get(list_fluxvm_nodes))
        .route("/fluxvm/capability", get(fluxvm_capability))
}

#[derive(Debug, Deserialize)]
pub struct FluxVmListQuery {
    pub namespace: Option<String>,
}

/// GET /fluxvm/vms
async fn list_disposable_vms(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<FluxVmListQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let scope = namespace_scope_from_query(
        &claims,
        &state.config.default_namespace,
        q.namespace.as_deref(),
    )?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let vms = workload::list_disposable_vms_scoped(client, &scope)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(vms))
}

/// POST /fluxvm/vms
async fn create_disposable_vm(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<workload::DisposableVmCreateRequest>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    enforce_namespace_access(
        &body.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let resp = workload::create_disposable_vm(client, body)
        .await
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "fluxvm_vm.created",
        &claims.username,
        "disposablevm",
        &resp.name,
        &format!("node={} ns={}", resp.node, resp.namespace),
    )
    .await;
    Ok((axum::http::StatusCode::CREATED, ok_json(resp)))
}

/// GET /fluxvm/vms/{namespace}/{name}
async fn get_disposable_vm(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Path((namespace, name)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    enforce_namespace_access(
        &namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let vm = workload::get_disposable_vm(client, &namespace, &name)
        .await
        .map_err(|e| AppError::NotFound(e.to_string()))?;
    Ok(ok_json(vm))
}

/// DELETE /fluxvm/vms/{namespace}/{name}
async fn delete_disposable_vm(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Path((namespace, name)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    enforce_namespace_access(
        &namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    workload::delete_disposable_vm(client, &namespace, &name)
        .await
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "fluxvm_vm.deleted",
        &claims.username,
        "disposablevm",
        &name,
        &format!("ns={namespace}"),
    )
    .await;
    Ok(ok_json(
        json!({ "deleted": true, "namespace": namespace, "name": name }),
    ))
}

/// GET /fluxvm/capability — whether the `DisposableVm` CRD (the sibling FluxVM repo's
/// `fluxvm-kube` operator) is installed on this cluster, so the UI can show a clear
/// "operator not detected" state instead of what looks like an empty, broken VM list.
async fn fluxvm_capability(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let available = workload::disposable_vm_crd_available(&client).await;
    Ok(ok_json(json!({ "available": available })))
}

/// GET /fluxvm/nodes
async fn list_fluxvm_nodes(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let nodes = node_pool::list_fluxvm_capable_nodes(client)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(nodes))
}
