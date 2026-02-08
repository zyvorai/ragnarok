use axum::{
    extract::{Path, Query, State},
    response::Json,
};
use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::models::{
    CreateVmRequest, VmActionRequest, SnapshotRequest, CloneVmRequest,
    VirtualMachine, VmListResponse,
};
use crate::services::VmService;

pub struct VmHandler {
    vm_service: Arc<VmService>,
}

impl VmHandler {
    pub fn new(vm_service: Arc<VmService>) -> Self {
        Self { vm_service }
    }
}

/// List all VMs
pub async fn list_vms(
    State(vm_service): State<Arc<VmService>>,
) -> Result<Json<VmListResponse>> {
    let vms = vm_service.list_vms(None).await?;

    Ok(Json(VmListResponse {
        total: vms.len(),
        vms,
    }))
}

/// Get a specific VM
pub async fn get_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<VirtualMachine>> {
    // Parse id as namespace/name or default/name
    let (namespace, name) = parse_vm_id(&id);

    let vm = vm_service.get_vm(&namespace, &name).await?;

    Ok(Json(vm))
}

/// Create a new VM
pub async fn create_vm(
    State(vm_service): State<Arc<VmService>>,
    Json(payload): Json<CreateVmRequest>,
) -> Result<Json<VirtualMachine>> {
    let vm = vm_service.create_vm(payload).await?;

    Ok(Json(vm))
}

/// Delete a VM
pub async fn delete_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.delete_vm(&namespace, &name).await?;

    Ok(Json(serde_json::json!({
        "status": "deleted",
        "vm_id": id,
    })))
}

/// Start a VM
pub async fn start_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.start_vm(&namespace, &name).await?;

    Ok(Json(serde_json::json!({
        "status": "starting",
        "vm_id": id,
    })))
}

/// Stop a VM
pub async fn stop_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
    Json(payload): Json<VmActionRequest>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.stop_vm(&namespace, &name, payload.force.unwrap_or(false)).await?;

    Ok(Json(serde_json::json!({
        "status": "stopping",
        "vm_id": id,
    })))
}

/// Restart a VM
pub async fn restart_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.restart_vm(&namespace, &name).await?;

    Ok(Json(serde_json::json!({
        "status": "restarting",
        "vm_id": id,
    })))
}

/// Pause a VM
pub async fn pause_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.pause_vm(&namespace, &name).await?;

    Ok(Json(serde_json::json!({
        "status": "pausing",
        "vm_id": id,
    })))
}

/// Resume a VM
pub async fn resume_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    vm_service.resume_vm(&namespace, &name).await?;

    Ok(Json(serde_json::json!({
        "status": "resuming",
        "vm_id": id,
    })))
}

/// Create a snapshot of a VM
pub async fn snapshot_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
    Json(payload): Json<SnapshotRequest>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_id(&id);

    let snapshot_id = vm_service
        .snapshot_vm(&namespace, &name, &payload.name)
        .await?;

    Ok(Json(serde_json::json!({
        "snapshot_id": snapshot_id,
        "vm_id": id,
        "name": payload.name,
    })))
}

/// Clone a VM
pub async fn clone_vm(
    State(vm_service): State<Arc<VmService>>,
    Path(id): Path<String>,
    Json(payload): Json<CloneVmRequest>,
) -> Result<Json<VirtualMachine>> {
    let (namespace, name) = parse_vm_id(&id);

    let cloned_vm = vm_service
        .clone_vm(&namespace, &name, &payload.name)
        .await?;

    Ok(Json(cloned_vm))
}

// Helper function to parse VM ID
fn parse_vm_id(id: &str) -> (String, String) {
    if let Some((ns, name)) = id.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        ("default".to_string(), id.to_string())
    }
}
