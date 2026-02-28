use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::models::{
    CloneVmRequest, CreateVmRequest, SnapshotRequest, VirtualMachine, VmActionRequest,
    VmListResponse,
};
use crate::AppState;

/// List all VMs
pub async fn list_vms(State(state): State<AppState>) -> Result<Json<VmListResponse>, AppError> {
    tracing::info!("Listing all VMs");

    // List VMs from default namespace (could be made configurable)
    let vms = state.vm_service.list_vms(Some("default")).await?;

    Ok(Json(VmListResponse {
        total: vms.len(),
        vms,
    }))
}

/// Get a specific VM
pub async fn get_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<VirtualMachine>, AppError> {
    tracing::info!("Getting VM: {}", id);

    // Parse id as namespace/name format or just name
    let (namespace, name) = parse_vm_id(&id);

    let vm = state.vm_service.get_vm(&namespace, &name).await?;

    Ok(Json(vm))
}

/// Create a new VM
pub async fn create_vm(
    State(state): State<AppState>,
    Json(payload): Json<CreateVmRequest>,
) -> Result<Json<VirtualMachine>, AppError> {
    tracing::info!("Creating VM: {}", payload.name);

    let vm = state.vm_service.create_vm(payload).await?;

    Ok(Json(vm))
}

/// Delete a VM
pub async fn delete_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Deleting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id);

    state.vm_service.delete_vm(&namespace, &name).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Start a VM
pub async fn start_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Starting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id);

    state.vm_service.start_vm(&namespace, &name).await?;

    Ok(Json(json!({
        "status": "starting",
        "vm_id": id,
        "namespace": namespace,
        "name": name
    })))
}

/// Stop a VM
pub async fn stop_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<VmActionRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Stopping VM: {} (force: {:?})", id, payload.force);

    let (namespace, name) = parse_vm_id(&id);
    let force = payload.force.unwrap_or(false);

    state.vm_service.stop_vm(&namespace, &name, force).await?;

    Ok(Json(json!({
        "status": "stopping",
        "vm_id": id,
        "namespace": namespace,
        "name": name
    })))
}

/// Restart a VM
pub async fn restart_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Restarting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id);

    state.vm_service.restart_vm(&namespace, &name).await?;

    Ok(Json(json!({
        "status": "restarting",
        "vm_id": id,
        "namespace": namespace,
        "name": name
    })))
}

/// Pause a VM
pub async fn pause_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Pausing VM: {}", id);

    let (namespace, name) = parse_vm_id(&id);

    state.vm_service.pause_vm(&namespace, &name).await?;

    Ok(Json(json!({
        "status": "pausing",
        "vm_id": id,
        "namespace": namespace,
        "name": name
    })))
}

/// Resume a VM
pub async fn resume_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Resuming VM: {}", id);

    let (namespace, name) = parse_vm_id(&id);

    state.vm_service.resume_vm(&namespace, &name).await?;

    Ok(Json(json!({
        "status": "resuming",
        "vm_id": id,
        "namespace": namespace,
        "name": name
    })))
}

/// Create a snapshot of a VM
pub async fn snapshot_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SnapshotRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!(
        "Creating snapshot of VM: {} with name: {}",
        id,
        payload.name
    );

    let (namespace, name) = parse_vm_id(&id);

    let snapshot_id = state
        .vm_service
        .snapshot_vm(&namespace, &name, &payload.name)
        .await?;

    Ok(Json(json!({
        "snapshot_id": snapshot_id,
        "vm_id": id,
        "name": payload.name,
        "namespace": namespace,
    })))
}

/// Clone a VM
pub async fn clone_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CloneVmRequest>,
) -> Result<Json<VirtualMachine>, AppError> {
    tracing::info!("Cloning VM: {} to {}", id, payload.name);

    let (namespace, name) = parse_vm_id(&id);

    let cloned_vm = state
        .vm_service
        .clone_vm(&namespace, &name, &payload.name)
        .await?;

    Ok(Json(cloned_vm))
}

/// Helper function to parse VM ID
/// Supports formats: "name" or "namespace/name"
fn parse_vm_id(id: &str) -> (String, String) {
    if let Some((ns, name)) = id.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        ("default".to_string(), id.to_string())
    }
}
