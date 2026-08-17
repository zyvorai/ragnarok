// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! REST surface for Ephemera disposable VMs — see `crate::ephemera` for the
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

use crate::ephemera::{node_pool, workload};
use crate::error::AppError;
use crate::middleware::cluster::ClusterContext;
use crate::routes::{cluster_opt, enforce_namespace_access, namespace_scope_from_query};
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: serde::Serialize>(data: T) -> Json<serde_json::Value> {
    Json(json!({ "success": true, "data": data }))
}

pub fn ephemera_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/ephemera/vms",
            get(list_disposable_vms).post(create_disposable_vm),
        )
        .route(
            "/ephemera/vms/{namespace}/{name}",
            get(get_disposable_vm).delete(delete_disposable_vm),
        )
        .route("/ephemera/nodes", get(list_ephemera_nodes))
        .route("/ephemera/capability", get(ephemera_capability))
}

#[derive(Debug, Deserialize)]
pub struct EphemeraListQuery {
    pub namespace: Option<String>,
}

/// GET /ephemera/vms
async fn list_disposable_vms(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<EphemeraListQuery>,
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

/// POST /ephemera/vms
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
        "ephemera_vm.created",
        &claims.username,
        "disposablevm",
        &resp.name,
        &format!("node={} ns={}", resp.node, resp.namespace),
    )
    .await;
    Ok((axum::http::StatusCode::CREATED, ok_json(resp)))
}

/// GET /ephemera/vms/{namespace}/{name}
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

/// DELETE /ephemera/vms/{namespace}/{name}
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
        "ephemera_vm.deleted",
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

/// GET /ephemera/capability — whether the `DisposableVm` CRD (the sibling Ephemera repo's
/// `ephemera-kube` operator) is installed on this cluster, so the UI can show a clear
/// "operator not detected" state instead of what looks like an empty, broken VM list.
async fn ephemera_capability(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let available = workload::disposable_vm_crd_available(&client).await;
    Ok(ok_json(json!({ "available": available })))
}

/// GET /ephemera/nodes
async fn list_ephemera_nodes(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let nodes = node_pool::list_ephemera_capable_nodes(client)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(nodes))
}
