// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use k8s_openapi::api::core::v1::Pod;
use kube::api::ListParams;
use kube::Api;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::kube::virt;
use crate::middleware::cluster::ClusterContext;
use crate::models::{
    CloneVmRequest, CreateVmRequest, SnapshotRequest, VirtualMachine, VmActionRequest,
};
use crate::routes::{
    cluster_opt, enforce_namespace_access, parse_vm_id_for_claims, validate_k8s_name,
    vm_list_scope_for_claims, PaginatedResponse, PaginationParams,
};
use crate::services::auth_service::Claims;
use crate::services::change_tracker::{ChangeHistory, ChangeTracker, DriftReport};
use crate::services::event_service::K8sEvent;
use crate::services::guest_agent_service::{GuestAgentService, GuestInfo};
use crate::services::network_debug_service::{NetworkDebugService, NetworkDiagnostics};
use crate::services::root_cause_service::{RootCauseAnalysis, RootCauseService};
use crate::services::security_service::{ClusterSecurityReport, SecurityReport, SecurityService};
use crate::services::state_intelligence::{StateIntelligence, StateIntelligenceService};
use crate::services::storage_intelligence::{StorageIntelligence, StorageIntelligenceService};
use crate::services::topology_service::TopologyGraph;
use crate::AppState;

async fn apply_vm_template_if_requested(
    state: &AppState,
    req: CreateVmRequest,
) -> Result<CreateVmRequest, AppError> {
    let Some(tid) = req.template_id.clone() else {
        return Ok(req);
    };

    let t = state.template_service.get(&tid).await?;
    Ok(crate::services::template_service::merge_create_vm_with_template(req, &t))
}

/// Resolves `ssh_key_ids` (saved keyring entries) to public-key strings and merges them into
/// `ssh_keys`, so `vm_service::create_vm`/`compose_cloud_init_user_data` need no changes --
/// everything converges into the one field they already read. IDs that don't resolve (deleted,
/// or belonging to another user) are silently skipped rather than erroring, matching the
/// template-merge path's best-effort posture above.
async fn apply_ssh_key_ids_if_requested(
    state: &AppState,
    claims: &Claims,
    mut req: CreateVmRequest,
) -> Result<CreateVmRequest, AppError> {
    let Some(ids) = req.ssh_key_ids.take().filter(|v| !v.is_empty()) else {
        return Ok(req);
    };

    let svc = crate::services::ssh_key_service::SshKeyService::new(state.db.clone());
    let all = svc.list_for_user(&claims.sub).await?;
    let mut resolved: Vec<String> = all
        .into_iter()
        .filter(|k| ids.contains(&k.id))
        .map(|k| k.public_key)
        .collect();
    if let Some(existing) = req.ssh_keys.take() {
        resolved.extend(existing);
    }
    resolved.sort();
    resolved.dedup();
    req.ssh_keys = if resolved.is_empty() { None } else { Some(resolved) };
    Ok(req)
}

/// List all VMs with pagination
pub async fn list_vms(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<VirtualMachine>>, AppError> {
    let scope = vm_list_scope_for_claims(&claims, &state.config.default_namespace);
    let mut vms = state
        .vm_service
        .list_vms_with_scope(cluster_opt(&cluster), scope)
        .await?;

    // Case-insensitive substring match against name/namespace/ip/image,
    // applied before pagination so it searches the whole scoped fleet
    // rather than just whichever page happens to be loaded.
    if let Some(search) = pagination
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let needle = search.to_lowercase();
        vms.retain(|vm| {
            vm.name.to_lowercase().contains(&needle)
                || vm.namespace.to_lowercase().contains(&needle)
                || vm.image.to_lowercase().contains(&needle)
                || vm
                    .ip_address
                    .as_deref()
                    .is_some_and(|ip| ip.to_lowercase().contains(&needle))
        });
    }

    Ok(Json(PaginatedResponse::from_vec(vms, &pagination)))
}

/// Get a specific VM
pub async fn get_vm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<VirtualMachine>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let vm = state
        .vm_service
        .get_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

    Ok(Json(vm))
}

/// Create a new VM
pub async fn create_vm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Json(payload): Json<CreateVmRequest>,
) -> Result<(StatusCode, Json<VirtualMachine>), AppError> {
    let mut payload = apply_vm_template_if_requested(&state, payload).await?;
    payload = apply_ssh_key_ids_if_requested(&state, &claims, payload).await?;
    validate_k8s_name(&payload.name, "VM name")?;
    let target_ns = payload
        .namespace
        .clone()
        .unwrap_or_else(|| state.config.default_namespace.clone());
    let k8s = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    payload =
        crate::confidential::apply_profile::apply_security_profile_to_vm_request(k8s, payload)
            .await?;
    if let Some(ref pool) = payload.runtime_pool_ref {
        let domains = crate::confidential::governance::list_trust_domains(&state.db).await?;
        for d in domains {
            if d.namespace_bindings.iter().any(|n| n == &target_ns)
                && !crate::confidential::governance::trust_domain_allows_pool(&d, pool)
            {
                return Err(AppError::Forbidden(format!(
                    "Trust domain '{}' does not allow runtime pool '{}'",
                    d.name, pool
                )));
            }
        }
    }
    enforce_namespace_access(
        target_ns.as_str(),
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    crate::middleware::quota::enforce_confidential_quotas(
        &state,
        cluster_opt(&cluster),
        &target_ns,
        &payload,
    )
    .await?;

    // Validate security-group/exposure inputs *before* creating the VM, so bad input fails
    // fast without leaving a VM behind -- everything past this point is best-effort (logged
    // as a response `warnings` entry, not a request failure) since the VM already exists.
    for sg_id in payload.security_groups.iter().flatten() {
        let group = state.security_group_service.get(sg_id).await?;
        if group.namespace != target_ns {
            return Err(AppError::ValidationError(format!(
                "Security group '{sg_id}' belongs to namespace '{}', not '{target_ns}'",
                group.namespace
            )));
        }
    }
    if let Some(exposure) = &payload.exposure {
        crate::services::exposure_service::ExposureService::validate_spec(exposure)?;
    }
    let security_groups = payload.security_groups.clone().unwrap_or_default();
    let exposure = payload.exposure.clone();

    tracing::info!("Creating VM: {} in namespace {}", payload.name, target_ns);

    let mut vm = state
        .vm_service
        .create_vm(cluster_opt(&cluster), payload, &target_ns)
        .await?;

    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "vm.created",
        &claims.username,
        "vm",
        &vm.name,
        &format!("namespace={target_ns}"),
    )
    .await;

    let mut warnings = Vec::new();
    if !security_groups.is_empty() {
        for sg_id in &security_groups {
            if let Err(e) = state
                .security_group_service
                .attach_to_vm(&target_ns, &vm.name, sg_id)
                .await
            {
                warnings.push(format!("security group '{sg_id}' attach failed: {e}"));
            }
        }
        if let Ok(client) = state.cluster_manager.get_client(cluster_opt(&cluster)).await {
            crate::routes::security_groups::reconcile_after_vm_create(
                client, &state, &target_ns, &vm.name,
            )
            .await;
        }
    }
    if let Some(exposure) = exposure {
        if let Err(e) = state
            .exposure_service
            .put_exposure(cluster_opt(&cluster), &target_ns, &vm.name, exposure, &claims.username)
            .await
        {
            warnings.push(format!("exposure provisioning failed: {e}"));
        }
    }
    if !warnings.is_empty() {
        vm.warnings = Some(warnings);
    }

    Ok((StatusCode::CREATED, Json(vm)))
}

/// Delete a VM
pub async fn delete_vm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    tracing::info!("Deleting VM: {}", id);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .delete_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

    // The generated NetworkPolicy/CiliumNetworkPolicy and exposure Service are Kubernetes
    // owner-referenced to the VM and get garbage-collected automatically; these DB rows
    // (security-group attachment, exposure intent) have no such GC and must be cleaned up
    // explicitly. Best-effort: the VM is already gone either way.
    if let Err(e) = state
        .security_group_service
        .delete_vm_associations(&namespace, &name)
        .await
    {
        tracing::warn!("Failed to clean up security group associations for {namespace}/{name}: {e}");
    }
    if let Err(e) = state.exposure_service.delete_vm_association(&namespace, &name).await {
        tracing::warn!("Failed to clean up exposure record for {namespace}/{name}: {e}");
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Start a VM
pub async fn start_vm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Starting VM: {}", id);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .start_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    payload: Option<Json<VmActionRequest>>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let force = payload.and_then(|p| p.force).unwrap_or(false);
    tracing::info!("Stopping VM: {} (force: {})", id, force);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .stop_vm(cluster_opt(&cluster), &namespace, &name, force)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Restarting VM: {}", id);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .restart_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Pausing VM: {}", id);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .pause_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!("Resuming VM: {}", id);

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .vm_service
        .resume_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<SnapshotRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    tracing::info!(
        "Creating snapshot of VM: {} with name: {}",
        id,
        payload.name
    );

    validate_k8s_name(&payload.name, "Snapshot name")?;
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    let snapshot_id = state
        .vm_service
        .snapshot_vm(cluster_opt(&cluster), &namespace, &name, &payload.name)
        .await?;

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
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<CloneVmRequest>,
) -> Result<(StatusCode, Json<VirtualMachine>), AppError> {
    tracing::info!("Cloning VM: {} to {}", id, payload.name);

    validate_k8s_name(&payload.name, "Clone name")?;
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    let cloned_vm = state
        .vm_service
        .clone_vm(cluster_opt(&cluster), &namespace, &name, &payload.name)
        .await?;

    Ok((StatusCode::CREATED, Json(cloned_vm)))
}

/// Get full state intelligence for a VM (with events, pod, node analysis)
pub async fn get_vm_state(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<StateIntelligence>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let cluster_id = cluster_opt(&cluster);
    let events = state
        .event_service
        .get_vm_events(cluster_id, &namespace, &name)
        .await
        .unwrap_or_default();
    let si = StateIntelligenceService::new(state.cluster_manager.clone());
    let analysis = si
        .analyze_full(cluster_id, &namespace, &name, &events)
        .await?;
    Ok(Json(analysis))
}

/// Get root cause analysis for a VM
pub async fn get_vm_root_cause(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<RootCauseAnalysis>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let rca = RootCauseService::new(state.cluster_manager.clone());
    let analysis = rca
        .analyze(
            cluster_opt(&cluster),
            &namespace,
            &name,
            &state.event_service,
        )
        .await?;
    Ok(Json(analysis))
}

/// Get topology graph for a single VM
pub async fn get_vm_topology(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<TopologyGraph>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let graph = state
        .topology_service
        .build_vm_topology(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(graph))
}

/// Get cluster-wide topology graph for all VMs
pub async fn get_cluster_topology(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<TopologyGraph>, AppError> {
    let scope = vm_list_scope_for_claims(&claims, &state.config.default_namespace);
    let graph = state
        .topology_service
        .build_cluster_topology(cluster_opt(&cluster), scope)
        .await?;
    Ok(Json(graph))
}

/// Get change history for a VM
pub async fn get_vm_changes(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<ChangeHistory>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let tracker = ChangeTracker::new(state.cluster_manager.clone());
    let history = tracker
        .get_change_history(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(history))
}

/// Get drift report for a VM compared to its baseline
pub async fn get_vm_drift(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<DriftReport>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let tracker = ChangeTracker::new(state.cluster_manager.clone());
    let report = tracker
        .get_drift_report(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(report))
}

/// Set the baseline spec snapshot for a VM
pub async fn set_vm_baseline(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    req: axum::extract::Request,
) -> Result<Json<serde_json::Value>, AppError> {
    let username = req
        .extensions()
        .get::<crate::services::auth_service::Claims>()
        .map(|c| c.username.clone())
        .unwrap_or_else(|| "unknown".to_string());
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let tracker = ChangeTracker::new(state.cluster_manager.clone());
    tracker
        .set_baseline(cluster_opt(&cluster), &namespace, &name, &username)
        .await?;
    Ok(Json(
        serde_json::json!({"status": "baseline_set", "vm": name}),
    ))
}

// ─── Security routes ───────────────────────────────────────────────────────────

/// Get security scan report for a single VM
pub async fn get_vm_security(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<SecurityReport>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let svc = SecurityService::new(state.cluster_manager.clone());
    let report = svc
        .scan_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(report))
}

/// Get cluster-wide security scan report
pub async fn get_cluster_security(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<ClusterSecurityReport>, AppError> {
    let scope = vm_list_scope_for_claims(&claims, &state.config.default_namespace);
    let svc = SecurityService::new(state.cluster_manager.clone());
    let report = svc.scan_cluster(cluster_opt(&cluster), scope).await?;
    Ok(Json(report))
}

// ─── Dev / Power User mode routes ──────────────────────────────────────────────

/// Get raw YAML representation of a VM
pub async fn get_vm_yaml(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await?;
    let vm = virt::get_vm(client, &namespace, &name).await?;
    let yaml_str = serde_yaml::to_string(&vm).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({
        "yaml": yaml_str,
        "name": name,
        "namespace": namespace,
    })))
}

// ─── Sprint 7: Guest Agent + Network Debug + Storage Intelligence ─────────────

/// Get guest agent information for a VM
pub async fn get_vm_guest_info(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<GuestInfo>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let svc = GuestAgentService::new(state.cluster_manager.clone());
    let info = svc
        .get_guest_info(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(info))
}

/// Get network diagnostics for a VM
pub async fn get_vm_network_debug(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<NetworkDiagnostics>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let svc = NetworkDebugService::new(state.cluster_manager.clone());
    let diag = svc
        .diagnose(
            cluster_opt(&cluster),
            &namespace,
            &name,
            &state.event_service,
        )
        .await?;
    Ok(Json(diag))
}

/// Get storage intelligence analysis for a VM
pub async fn get_vm_storage_intelligence(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<StorageIntelligence>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let svc = StorageIntelligenceService::new(state.cluster_manager.clone());
    let intel = svc
        .analyze(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(intel))
}

/// Get virt-launcher pod details for a VM
pub async fn get_vm_pod(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await?;
    let pods: Api<Pod> = Api::namespaced(client, &namespace);
    let lp = ListParams::default().labels(&format!("kubevirt.io/domain={}", name));
    let pod_list = pods.list(&lp).await?;

    if let Some(pod) = pod_list.items.first() {
        let pod_name = pod.metadata.name.clone().unwrap_or_default();
        let phase = pod
            .status
            .as_ref()
            .and_then(|s| s.phase.clone())
            .unwrap_or_default();
        let node = pod
            .spec
            .as_ref()
            .and_then(|s| s.node_name.clone())
            .or_else(|| {
                pod.status
                    .as_ref()
                    .and_then(|s| s.nominated_node_name.clone())
            });
        let containers: Vec<serde_json::Value> = pod
            .status
            .as_ref()
            .and_then(|s| s.container_statuses.as_ref())
            .map(|statuses| {
                statuses
                    .iter()
                    .map(|cs| {
                        serde_json::json!({
                            "name": cs.name,
                            "ready": cs.ready,
                            "restart_count": cs.restart_count,
                            "image": cs.image.clone(),
                            "started": cs.started,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let start_time = pod.status.as_ref().and_then(|s| {
            s.start_time
                .as_ref()
                .map(|t| crate::kube::jiff_compat::jiff_to_rfc3339(&t.0))
        });

        Ok(Json(serde_json::json!({
            "pod_name": pod_name,
            "phase": phase,
            "node": node,
            "start_time": start_time,
            "containers": containers,
            "labels": pod.metadata.labels,
            "annotations": pod.metadata.annotations,
        })))
    } else {
        Err(AppError::NotFound(format!(
            "No virt-launcher pod found for VM {}",
            name
        )))
    }
}

/// Get Kubernetes events for a specific VM
pub async fn get_vm_events(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<Vec<K8sEvent>>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let events = state
        .event_service
        .get_vm_events(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(events))
}

/// List snapshots for a VM (newest first)
pub async fn list_vm_snapshots(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Value>>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let snaps = state
        .vm_service
        .list_snapshots(cluster_opt(&cluster), &namespace, &name)
        .await?;

    let items: Vec<Value> = snaps
        .into_iter()
        .filter_map(|s| {
            let snap_name = s.metadata.name?;
            let ready = s.status.as_ref().and_then(|st| st.ready_to_use);
            let phase = Some(
                if ready == Some(true) {
                    "ready"
                } else {
                    "pending"
                }
                .to_string(),
            );
            let created_at = s
                .metadata
                .creation_timestamp
                .map(|t| crate::kube::jiff_compat::jiff_to_rfc3339(&t.0));
            Some(json!({
                "name": snap_name,
                "namespace": namespace,
                "vm_name": name,
                "phase": phase,
                "ready_to_use": ready,
                "created_at": created_at,
            }))
        })
        .collect();

    Ok(Json(items))
}

/// Restore a VM from a snapshot
pub async fn restore_vm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<RestoreRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    crate::routes::validate_k8s_name(&payload.snapshot_name, "Snapshot name")?;
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await?;
    let restore =
        crate::kube::virt::create_restore(client, &namespace, &name, &payload.snapshot_name)
            .await?;

    let restore_name = restore
        .metadata
        .name
        .unwrap_or_else(|| "unknown".to_string());
    tracing::info!(
        "Restore initiated for VM {}/{} from snapshot {}",
        namespace,
        name,
        payload.snapshot_name
    );

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "status": "restore_initiated",
            "restore_name": restore_name,
            "vm": name,
            "snapshot": payload.snapshot_name,
        })),
    ))
}

#[derive(Debug, serde::Deserialize)]
pub struct RestoreRequest {
    pub snapshot_name: String,
}

/// POST /vms/{id}/attestation — ingest guest SNP/TDX report
pub async fn submit_vm_attestation(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(report): Json<crate::confidential::attestation::AttestationReport>,
) -> Result<Json<VirtualMachine>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    if report.vm_id != name {
        return Err(AppError::ValidationError(format!(
            "report vm_id '{}' does not match VM '{}'",
            report.vm_id, name
        )));
    }
    let vm = state
        .vm_service
        .submit_attestation(cluster_opt(&cluster), &namespace, &name, report)
        .await?;
    Ok(Json(vm))
}
