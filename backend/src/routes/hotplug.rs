// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde::Deserialize;

use crate::error::AppError;
use crate::routes::parse_vm_id_for_claims;
use crate::services::auth_service::Claims;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct AddDiskRequest {
    pub volume_name: String,
    pub pvc_name: String,
    pub bus: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddInterfaceRequest {
    pub name: String,
    pub network_attachment: Option<String>,
}

/// Hot-plug a disk to a running VM via KubeVirt addvolume subresource API
pub async fn add_disk(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(payload): Json<AddDiskRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    crate::routes::validate_k8s_name(&payload.volume_name, "Volume name")?;
    crate::routes::validate_k8s_name(&payload.pvc_name, "PVC name")?;

    let bus = payload.bus.as_deref().unwrap_or("scsi");
    let body = serde_json::json!({
        "name": payload.volume_name,
        "disk": {
            "name": payload.volume_name,
            "disk": { "bus": bus }
        },
        "volumeSource": {
            "persistentVolumeClaim": {
                "claimName": payload.pvc_name
            }
        }
    });

    let url = format!(
        "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachines/{}/addvolume",
        namespace, name
    );
    let request = http::Request::put(&url)
        .body(serde_json::to_vec(&body).unwrap_or_default())
        .map_err(|e| AppError::Internal(format!("Failed to build addvolume request: {}", e)))?;

    let client = state.vm_service.kube_client(None).await?;
    client
        .request_text(request)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to hot-plug disk: {}", e)))?;

    tracing::info!(
        "Hot-plugged disk {} (PVC: {}) to VM {}/{}",
        payload.volume_name,
        payload.pvc_name,
        namespace,
        name
    );

    Ok(Json(serde_json::json!({
        "status": "success",
        "message": format!("Disk {} hot-plugged to VM {}", payload.volume_name, name),
    })))
}

/// Hot-unplug a disk from a running VM via KubeVirt removevolume subresource API
pub async fn remove_disk(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path((id, disk_name)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    crate::routes::validate_k8s_name(&disk_name, "Disk name")?;

    let body = serde_json::json!({
        "name": disk_name
    });

    let url = format!(
        "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachines/{}/removevolume",
        namespace, name
    );
    let request = http::Request::put(&url)
        .body(serde_json::to_vec(&body).unwrap_or_default())
        .map_err(|e| AppError::Internal(format!("Failed to build removevolume request: {}", e)))?;

    let client = state.vm_service.kube_client(None).await?;
    client
        .request_text(request)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to remove disk: {}", e)))?;

    tracing::info!(
        "Hot-unplugged disk {} from VM {}/{}",
        disk_name,
        namespace,
        name
    );

    Ok(StatusCode::NO_CONTENT)
}
