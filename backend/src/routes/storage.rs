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
use crate::models::{AttachVolumeRequest, CreateVolumeRequest, Volume};
use crate::routes::{
    cluster_opt, namespace_scope_for_claims, parse_vm_id_for_claims, validate_k8s_name,
    PaginatedResponse, PaginationParams,
};
use crate::services::auth_service::Claims;
use crate::AppState;

/// List all storage volumes (PersistentVolumeClaims) with pagination
pub async fn list_volumes(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Volume>>, AppError> {
    let scope = namespace_scope_for_claims(&claims, &state.config.default_namespace);
    let volumes = state
        .storage_service
        .list_volumes(cluster_opt(&cluster), scope)
        .await?;

    Ok(Json(PaginatedResponse::from_vec(volumes, &pagination)))
}

/// Create a new storage volume (PersistentVolumeClaim)
pub async fn create_volume(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Json(payload): Json<CreateVolumeRequest>,
) -> Result<(StatusCode, Json<Volume>), AppError> {
    tracing::info!("Creating storage volume: {}", payload.name);

    validate_k8s_name(&payload.name, "Volume name")?;
    validate_k8s_name(&payload.storage_class, "Storage class")?;

    static SIZE_RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let size_regex = SIZE_RE.get_or_init(|| {
        regex::Regex::new(r"^\d+(Mi|Gi|Ki|Ti|M|G|K|T)$").expect("Size regex is valid")
    });
    if !size_regex.is_match(&payload.size) {
        return Err(AppError::ValidationError(
            "Volume size must be in format like '10Gi', '500Mi', etc.".to_string(),
        ));
    }

    let namespace = &state.config.default_namespace;

    let volume = state
        .storage_service
        .create_volume(
            cluster_opt(&cluster),
            namespace,
            &payload.name,
            &payload.size,
            &payload.storage_class,
        )
        .await?;

    tracing::info!(
        "Volume '{}' created in namespace={} (size={} class={})",
        payload.name,
        namespace,
        payload.size,
        payload.storage_class
    );
    Ok((StatusCode::CREATED, Json(volume)))
}

/// Attach a volume (PVC) to a VM
pub async fn attach_volume(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<AttachVolumeRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Attaching volume {} to VM {}", payload.volume_name, id);

    validate_k8s_name(&payload.volume_name, "Volume name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .storage_service
        .attach_volume(
            cluster_opt(&cluster),
            &namespace,
            &name,
            &payload.volume_name,
            payload.mount_path.as_deref(),
        )
        .await?;

    tracing::info!(
        "Volume {} attached to VM {}/{} successfully",
        payload.volume_name,
        namespace,
        name
    );
    Ok(Json(json!({
        "status": "success",
        "message": "Volume attachment initiated (requires VM spec update)",
        "vm_id": id,
        "namespace": namespace,
        "vm_name": name,
        "volume": payload.volume_name,
    })))
}

/// Detach a volume from a VM
pub async fn detach_volume(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path((id, volume_name)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Detaching volume {} from VM {}", volume_name, id);

    validate_k8s_name(&volume_name, "Volume name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .storage_service
        .detach_volume(cluster_opt(&cluster), &namespace, &name, &volume_name)
        .await?;

    tracing::info!(
        "Volume {} detached from VM {}/{} successfully",
        volume_name,
        namespace,
        name
    );
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Serialize)]
pub struct StorageClassRecommendation {
    pub name: String,
    pub provisioner: Option<String>,
    pub is_default: bool,
    pub recommendation: String,
}

/// Heuristic storage class recommendations from cluster StorageClass list.
pub async fn storage_class_recommendations(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<Vec<StorageClassRecommendation>>, AppError> {
    use k8s_openapi::api::storage::v1::StorageClass;
    use kube::api::ListParams;
    use kube::Api;

    let client = state
        .cluster_manager
        .get_client(cluster.0.as_deref())
        .await?;
    let api: Api<StorageClass> = Api::all(client);
    let list = api
        .list(&ListParams::default())
        .await
        .map_err(|e| AppError::Internal(format!("StorageClass list: {}", e)))?;

    let mut recs = Vec::new();
    for sc in list.items {
        let name = sc.metadata.name.clone().unwrap_or_default();
        let provisioner = sc.provisioner.clone();
        let is_default = sc
            .metadata
            .annotations
            .as_ref()
            .and_then(|a| a.get("storageclass.kubernetes.io/is-default-class"))
            .map(|v| v == "true")
            .unwrap_or(false);
        let recommendation = if provisioner.contains("csi") || provisioner.contains("rbd") {
            "Good for production VM disks (CSI block)"
        } else if provisioner.contains("hostpath") || provisioner.contains("local") {
            "Dev/lab only — not HA"
        } else {
            "Review provisioner fit for VM workloads"
        };
        recs.push(StorageClassRecommendation {
            name,
            provisioner: Some(provisioner),
            is_default,
            recommendation: recommendation.to_string(),
        });
    }
    Ok(Json(recs))
}
