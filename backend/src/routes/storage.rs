use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::models::{AttachVolumeRequest, CreateVolumeRequest, Volume};
use crate::AppState;

/// List all storage volumes (PersistentVolumeClaims)
pub async fn list_volumes(State(state): State<AppState>) -> Result<Json<Vec<Volume>>, AppError> {
    tracing::info!("Listing storage volumes");

    // List volumes from default namespace (could be made configurable)
    let volumes = state.storage_service.list_volumes(Some("default")).await?;

    Ok(Json(volumes))
}

/// Create a new storage volume (PersistentVolumeClaim)
pub async fn create_volume(
    State(state): State<AppState>,
    Json(payload): Json<CreateVolumeRequest>,
) -> Result<(StatusCode, Json<Volume>), AppError> {
    tracing::info!("Creating storage volume: {}", payload.name);

    let namespace = "default";

    let volume = state
        .storage_service
        .create_volume(
            namespace,
            &payload.name,
            &payload.size,
            &payload.storage_class,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(volume)))
}

/// Attach a volume (PVC) to a VM
pub async fn attach_volume(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AttachVolumeRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Attaching volume {} to VM {}", payload.volume_name, id);

    // Parse VM ID (namespace/name or just name)
    let (namespace, name) = if let Some((ns, vm_name)) = id.split_once('/') {
        (ns.to_string(), vm_name.to_string())
    } else {
        ("default".to_string(), id.clone())
    };

    state
        .storage_service
        .attach_volume(
            &namespace,
            &name,
            &payload.volume_name,
            payload.mount_path.as_deref(),
        )
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Volume attachment initiated (requires VM spec update)",
        "vm_id": id,
        "namespace": namespace,
        "vm_name": name,
        "volume": payload.volume_name,
    })))
}
