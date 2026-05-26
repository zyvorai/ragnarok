// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::middleware::cluster::ClusterContext;
use crate::models::{AttachNetworkRequest, Network};
use crate::routes::{
    cluster_opt, namespace_scope_for_claims, parse_vm_id_for_claims, validate_k8s_name,
    PaginatedResponse, PaginationParams,
};
use crate::services::auth_service::Claims;
use crate::AppState;

/// List all available networks with pagination
pub async fn list_networks(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Network>>, AppError> {
    let scope = namespace_scope_for_claims(&claims, &state.config.default_namespace);
    let networks = state
        .network_service
        .list_networks(cluster_opt(&cluster), scope)
        .await?;

    Ok(Json(PaginatedResponse::from_vec(networks, &pagination)))
}

/// Attach a network to a VM
pub async fn attach_network(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<AttachNetworkRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Attaching network {} to VM {}", payload.network_name, id);

    validate_k8s_name(&payload.network_name, "Network name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .network_service
        .attach_network(
            cluster_opt(&cluster),
            &namespace,
            &name,
            &payload.network_name,
            payload.interface_name.as_deref(),
        )
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Network attachment initiated (requires VM spec update)",
        "vm_id": id,
        "namespace": namespace,
        "vm_name": name,
        "network": payload.network_name,
    })))
}

/// Detach a network from a VM
pub async fn detach_network(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path((id, network_name)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Detaching network {} from VM {}", network_name, id);

    validate_k8s_name(&network_name, "Network name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .network_service
        .detach_network(cluster_opt(&cluster), &namespace, &name, &network_name)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
