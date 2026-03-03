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
use crate::routes::{parse_vm_id, validate_k8s_name};
use crate::AppState;

/// List all VMs
pub async fn list_vms(State(state): State<AppState>) -> Result<Json<VmListResponse>, AppError> {
    tracing::debug!("Listing all VMs in namespace={}", state.config.default_namespace);

    let vms = state
        .vm_service
        .list_vms(Some(&state.config.default_namespace))
        .await?;

    tracing::debug!("Listed {} VMs", vms.len());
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
    tracing::debug!("Getting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    tracing::debug!("Resolved VM id={} -> namespace={} name={}", id, namespace, name);
    let vm = state.vm_service.get_vm(&namespace, &name).await?;

    tracing::debug!("VM {} status={:?} cpu={} memory={}", vm.name, vm.status, vm.cpu, vm.memory);
    Ok(Json(vm))
}

/// Create a new VM
pub async fn create_vm(
    State(state): State<AppState>,
    Json(payload): Json<CreateVmRequest>,
) -> Result<(StatusCode, Json<VirtualMachine>), AppError> {
    tracing::info!("Creating VM: {}", payload.name);
    tracing::debug!(
        "Create VM payload: name='{}' cpu={} memory='{}' disk='{}' image='{}' namespace={:?} auto_start={:?}",
        payload.name, payload.cpu, payload.memory, payload.disk, payload.image, payload.namespace, payload.auto_start
    );

    let vm = state
        .vm_service
        .create_vm(payload, &state.config.default_namespace)
        .await?;

    tracing::debug!("VM '{}' created successfully in namespace={} status={:?}", vm.name, vm.namespace, vm.status);
    Ok((StatusCode::CREATED, Json(vm)))
}

/// Delete a VM
pub async fn delete_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Deleting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.delete_vm(&namespace, &name).await?;
    tracing::debug!("VM {} deleted from namespace={}", name, namespace);

    Ok(StatusCode::NO_CONTENT)
}

/// Start a VM
pub async fn start_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Starting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.start_vm(&namespace, &name).await?;
    tracing::debug!("VM {} start requested in namespace={}", name, namespace);

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "starting",
            "vm_id": id,
            "namespace": namespace,
            "name": name
        })),
    ))
}

/// Stop a VM
pub async fn stop_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    payload: Option<Json<VmActionRequest>>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let force = payload.and_then(|p| p.force).unwrap_or(false);
    tracing::info!("Stopping VM: {} (force: {})", id, force);
    tracing::debug!("Stop request: id='{}' force={}", id, force);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.stop_vm(&namespace, &name, force).await?;
    tracing::debug!("VM {} stop requested in namespace={} force={}", name, namespace, force);

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "stopping",
            "vm_id": id,
            "namespace": namespace,
            "name": name
        })),
    ))
}

/// Restart a VM
pub async fn restart_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Restarting VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.restart_vm(&namespace, &name).await?;
    tracing::debug!("VM {} restart requested in namespace={}", name, namespace);

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "restarting",
            "vm_id": id,
            "namespace": namespace,
            "name": name
        })),
    ))
}

/// Pause a VM
pub async fn pause_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Pausing VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.pause_vm(&namespace, &name).await?;
    tracing::debug!("VM {} pause requested in namespace={}", name, namespace);

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "pausing",
            "vm_id": id,
            "namespace": namespace,
            "name": name
        })),
    ))
}

/// Resume a VM
pub async fn resume_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Resuming VM: {}", id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    state.vm_service.resume_vm(&namespace, &name).await?;
    tracing::debug!("VM {} resume requested in namespace={}", name, namespace);

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "resuming",
            "vm_id": id,
            "namespace": namespace,
            "name": name
        })),
    ))
}

/// Create a snapshot of a VM
pub async fn snapshot_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SnapshotRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!(
        "Creating snapshot of VM: {} with name: {}",
        id,
        payload.name
    );

    tracing::debug!("Validating snapshot name: '{}'", payload.name);
    validate_k8s_name(&payload.name, "Snapshot name")?;
    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    tracing::debug!("Snapshot target: namespace={} vm_name={} snapshot_name={}", namespace, name, payload.name);

    let snapshot_id = state
        .vm_service
        .snapshot_vm(&namespace, &name, &payload.name)
        .await?;
    tracing::debug!("Snapshot '{}' created for VM {} in namespace={}", snapshot_id, name, namespace);

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "snapshot_id": snapshot_id,
            "vm_id": id,
            "name": payload.name,
            "namespace": namespace,
        })),
    ))
}

/// Clone a VM
pub async fn clone_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CloneVmRequest>,
) -> Result<(StatusCode, Json<VirtualMachine>), AppError> {
    tracing::info!("Cloning VM: {} to {}", id, payload.name);

    tracing::debug!("Validating clone name: '{}'", payload.name);
    validate_k8s_name(&payload.name, "Clone name")?;
    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    tracing::debug!("Clone source: namespace={} vm_name={} clone_name={}", namespace, name, payload.name);

    let cloned_vm = state
        .vm_service
        .clone_vm(&namespace, &name, &payload.name)
        .await?;
    tracing::debug!("VM {} cloned as '{}' in namespace={}", name, cloned_vm.name, namespace);

    Ok((StatusCode::CREATED, Json(cloned_vm)))
}
