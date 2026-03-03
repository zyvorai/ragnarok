use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::models::{AttachVolumeRequest, CreateVolumeRequest, Volume};
use crate::routes::{parse_vm_id, validate_k8s_name};
use crate::AppState;

/// List all storage volumes (PersistentVolumeClaims)
pub async fn list_volumes(State(state): State<AppState>) -> Result<Json<Vec<Volume>>, AppError> {
    tracing::debug!("Listing storage volumes");

    let volumes = state
        .storage_service
        .list_volumes(Some(&state.config.default_namespace))
        .await?;

    tracing::debug!("Listed {} volumes in namespace={}", volumes.len(), state.config.default_namespace);
    Ok(Json(volumes))
}

/// Create a new storage volume (PersistentVolumeClaim)
pub async fn create_volume(
    State(state): State<AppState>,
    Json(payload): Json<CreateVolumeRequest>,
) -> Result<(StatusCode, Json<Volume>), AppError> {
    tracing::info!("Creating storage volume: {}", payload.name);

    tracing::debug!("Validating volume: name='{}' size='{}' storage_class='{}'", payload.name, payload.size, payload.storage_class);
    validate_k8s_name(&payload.name, "Volume name")?;
    validate_k8s_name(&payload.storage_class, "Storage class")?;

    // Validate size format (e.g., "10Gi", "500Mi")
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
            namespace,
            &payload.name,
            &payload.size,
            &payload.storage_class,
        )
        .await?;

    tracing::info!("Volume '{}' created in namespace={} (size={} class={})", payload.name, namespace, payload.size, payload.storage_class);
    Ok((StatusCode::CREATED, Json(volume)))
}

/// Attach a volume (PVC) to a VM
pub async fn attach_volume(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AttachVolumeRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Attaching volume {} to VM {}", payload.volume_name, id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;

    tracing::debug!("Resolved VM for volume attach: namespace={} name={} mount_path={:?}", namespace, name, payload.mount_path);

    state
        .storage_service
        .attach_volume(
            &namespace,
            &name,
            &payload.volume_name,
            payload.mount_path.as_deref(),
        )
        .await?;

    tracing::info!("Volume {} attached to VM {}/{} successfully", payload.volume_name, namespace, name);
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
    Path((id, volume_name)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Detaching volume {} from VM {}", volume_name, id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;

    tracing::debug!("Resolved VM for volume detach: namespace={} name={}", namespace, name);

    state
        .storage_service
        .detach_volume(&namespace, &name, &volume_name)
        .await?;

    tracing::info!("Volume {} detached from VM {}/{} successfully", volume_name, namespace, name);
    Ok(StatusCode::NO_CONTENT)
}
