// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    response::Json,
    Extension,
};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::kube::virt;
use crate::middleware::cluster::ClusterContext;
use crate::routes::{
    cluster_opt, parse_vm_id_for_claims, validate_k8s_name, validate_memory_format,
};
use crate::services::auth_service::Claims;
use crate::AppState;

/// Hardware summary for a VM
#[derive(Debug, Serialize)]
pub struct HardwareInfo {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disks: Vec<DiskInfo>,
    pub interfaces: Vec<InterfaceInfo>,
    pub running: bool,
}

#[derive(Debug, Serialize)]
pub struct CpuInfo {
    pub cores: u32,
    pub cores_limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct MemoryInfo {
    pub requested: String,
    pub limit: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub bus: String,
    pub volume_type: String,
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct InterfaceInfo {
    pub name: String,
    pub model: Option<String>,
    pub network: String,
    pub has_masquerade: bool,
}

#[derive(Debug, Deserialize)]
pub struct SetCpuRequest {
    pub cores: u32,
}

#[derive(Debug, Deserialize)]
pub struct SetMemoryRequest {
    pub memory: String,
}

#[derive(Debug, Deserialize)]
pub struct AddInterfaceRequest {
    pub name: String,
    pub network: String,
}

/// GET /vms/{id}/hardware — Read full hardware spec
pub async fn get_hardware(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<HardwareInfo>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let client = state.cluster_manager.get_client(None).await?;
    let vm = virt::get_vm(client, &namespace, &name).await?;

    let resources = &vm.spec.template.spec.domain.resources;
    let cpu_str = &resources.requests.cpu;
    let cpu_cores: u32 = if cpu_str.ends_with('m') {
        let millis: u32 = cpu_str.trim_end_matches('m').parse().unwrap_or(1000);
        millis.div_ceil(1000)
    } else {
        cpu_str.parse().unwrap_or(1)
    };

    let cpu_limit = resources.limits.as_ref().map(|l| {
        if l.cpu.ends_with('m') {
            let m: u32 = l.cpu.trim_end_matches('m').parse().unwrap_or(1000);
            m.div_ceil(1000)
        } else {
            l.cpu.parse().unwrap_or(1)
        }
    });

    let disks = vm
        .spec
        .template
        .spec
        .domain
        .devices
        .disks
        .as_ref()
        .map(|disks| {
            disks
                .iter()
                .map(|d| {
                    let vol = vm
                        .spec
                        .template
                        .spec
                        .volumes
                        .as_ref()
                        .and_then(|vols| vols.iter().find(|v| v.name == d.name));
                    let (vol_type, source) = match vol {
                        Some(v) if v.container_disk.is_some() => (
                            "container_disk".to_string(),
                            v.container_disk
                                .as_ref()
                                .map(|cd| cd.image.clone())
                                .unwrap_or_default(),
                        ),
                        Some(v) if v.persistent_volume_claim.is_some() => (
                            "pvc".to_string(),
                            v.persistent_volume_claim
                                .as_ref()
                                .map(|p| p.claim_name.clone())
                                .unwrap_or_default(),
                        ),
                        Some(v) if v.data_volume.is_some() => (
                            "datavolume".to_string(),
                            v.data_volume
                                .as_ref()
                                .map(|dv| dv.name.clone())
                                .unwrap_or_default(),
                        ),
                        Some(v) if v.cloud_init_no_cloud.is_some() => {
                            ("cloud_init".to_string(), String::new())
                        }
                        Some(v) if v.empty_disk.is_some() => {
                            ("empty_disk".to_string(), String::new())
                        }
                        _ => ("unknown".to_string(), String::new()),
                    };
                    DiskInfo {
                        name: d.name.clone(),
                        bus: d.disk.bus.clone(),
                        volume_type: vol_type,
                        source,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let interfaces = vm
        .spec
        .template
        .spec
        .domain
        .devices
        .interfaces
        .as_ref()
        .map(|ifaces| {
            ifaces
                .iter()
                .map(|i| {
                    let network = vm
                        .spec
                        .template
                        .spec
                        .networks
                        .as_ref()
                        .and_then(|nets| nets.iter().find(|n| n.name == i.name))
                        .map(|n| n.name.clone())
                        .unwrap_or_else(|| i.name.clone());
                    InterfaceInfo {
                        name: i.name.clone(),
                        model: None,
                        network,
                        has_masquerade: i.masquerade.is_some(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let running = vm.spec.running.unwrap_or(false);

    Ok(Json(HardwareInfo {
        cpu: CpuInfo {
            cores: cpu_cores,
            cores_limit: cpu_limit,
        },
        memory: MemoryInfo {
            requested: resources.requests.memory.clone(),
            limit: resources.limits.as_ref().map(|l| l.memory.clone()),
        },
        disks,
        interfaces,
        running,
    }))
}

/// PUT /vms/{id}/hardware/cpu — Update CPU cores
pub async fn set_cpu(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(payload): Json<SetCpuRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.cores == 0 || payload.cores > 64 {
        return Err(AppError::ValidationError(
            "CPU cores must be between 1 and 64".to_string(),
        ));
    }

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let client = state.cluster_manager.get_client(None).await?;
    let api: kube::Api<virt::VirtualMachine> = kube::Api::namespaced(client, &namespace);

    let mut vm = api.get(&name).await?;
    let cores_str = payload.cores.to_string();
    vm.spec.template.spec.domain.resources.requests.cpu = cores_str.clone();
    if let Some(ref mut limits) = vm.spec.template.spec.domain.resources.limits {
        limits.cpu = cores_str;
    }

    api.replace(&name, &kube::api::PostParams::default(), &vm)
        .await
        .map_err(|e| {
            if let kube::Error::Api(ref ae) = e {
                if ae.code == 409 {
                    return AppError::Conflict("VM was modified concurrently. Retry.".to_string());
                }
            }
            e.into()
        })?;

    tracing::info!(
        "Updated CPU to {} cores for VM {}/{}",
        payload.cores,
        namespace,
        name
    );
    Ok(Json(
        serde_json::json!({"status": "updated", "cpu_cores": payload.cores}),
    ))
}

/// PUT /vms/{id}/hardware/memory — Update memory
pub async fn set_memory(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(payload): Json<SetMemoryRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    validate_memory_format(&payload.memory)?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let client = state.cluster_manager.get_client(None).await?;
    let api: kube::Api<virt::VirtualMachine> = kube::Api::namespaced(client, &namespace);

    let mut vm = api.get(&name).await?;
    vm.spec.template.spec.domain.resources.requests.memory = payload.memory.clone();
    if let Some(ref mut limits) = vm.spec.template.spec.domain.resources.limits {
        limits.memory = payload.memory.clone();
    }

    api.replace(&name, &kube::api::PostParams::default(), &vm)
        .await
        .map_err(|e| {
            if let kube::Error::Api(ref ae) = e {
                if ae.code == 409 {
                    return AppError::Conflict("VM was modified concurrently. Retry.".to_string());
                }
            }
            e.into()
        })?;

    tracing::info!(
        "Updated memory to {} for VM {}/{}",
        payload.memory,
        namespace,
        name
    );
    Ok(Json(
        serde_json::json!({"status": "updated", "memory": payload.memory}),
    ))
}

/// POST /vms/{id}/hardware/interfaces — Add a network interface
pub async fn add_interface(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(payload): Json<AddInterfaceRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    validate_k8s_name(&payload.name, "Interface name")?;
    validate_k8s_name(&payload.network, "Network name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .network_service
        .attach_network(
            cluster_opt(&cluster),
            &namespace,
            &name,
            &payload.network,
            Some(&payload.name),
        )
        .await?;

    Ok(Json(serde_json::json!({
        "status": "added",
        "interface": payload.name,
        "network": payload.network,
    })))
}

/// DELETE /vms/{id}/hardware/interfaces/{iface_name} — Remove a network interface
pub async fn remove_interface(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path((id, iface_name)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    validate_k8s_name(&iface_name, "Interface name")?;

    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;

    state
        .network_service
        .detach_network(cluster_opt(&cluster), &namespace, &name, &iface_name)
        .await?;

    Ok(Json(
        serde_json::json!({"status": "removed", "interface": iface_name}),
    ))
}
