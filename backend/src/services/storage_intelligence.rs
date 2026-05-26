// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::kube::virt;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use k8s_openapi::api::core::v1::PersistentVolumeClaim;
use kube::api::ListParams;
use kube::Api;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageIntelligence {
    pub vm_name: String,
    pub namespace: String,
    pub volumes: Vec<VolumeIntelligence>,
    pub snapshots: Vec<SnapshotInfo>,
    pub snapshot_lineage: Vec<SnapshotLineageItem>,
    pub storage_health: StorageHealth,
    pub issues: Vec<StorageIssue>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeIntelligence {
    pub name: String,
    pub volume_type: String,
    pub size: Option<String>,
    pub storage_class: Option<String>,
    pub access_mode: Option<String>,
    pub phase: Option<String>,
    pub bus: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub name: String,
    pub created_at: Option<String>,
    pub ready: bool,
    pub source_vm: String,
    pub size_estimate: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotLineageItem {
    pub name: String,
    pub parent: Option<String>,
    pub created_at: Option<String>,
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageHealth {
    pub overall: String,
    pub pvc_bound_count: usize,
    pub pvc_pending_count: usize,
    pub pvc_lost_count: usize,
    pub total_storage_requested: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageIssue {
    pub severity: String,
    pub title: String,
    pub description: String,
    pub volume: Option<String>,
}

pub struct StorageIntelligenceService {
    kube: ClusterKube,
}

impl StorageIntelligenceService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Perform full storage intelligence analysis for a VM.
    pub async fn analyze(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<StorageIntelligence> {
        let client = self.kube.client(cluster_id).await?;
        let vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

        let spec_volumes = vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .cloned()
            .unwrap_or_default();
        let spec_disks = vm
            .spec
            .template
            .spec
            .domain
            .devices
            .disks
            .as_ref()
            .cloned()
            .unwrap_or_default();

        // 2. Build volume intelligence entries
        let mut volumes: Vec<VolumeIntelligence> = Vec::new();
        let mut pvc_names: Vec<String> = Vec::new();
        let mut has_container_disk = false;
        let mut has_pvc = false;

        for vol in &spec_volumes {
            let bus = spec_disks
                .iter()
                .find(|d| d.name == vol.name)
                .map(|d| d.disk.bus.clone())
                .unwrap_or_else(|| "virtio".to_string());

            let (volume_type, pvc_claim_name) = if vol.container_disk.is_some() {
                has_container_disk = true;
                ("container_disk".to_string(), None)
            } else if let Some(ref pvc) = vol.persistent_volume_claim {
                has_pvc = true;
                pvc_names.push(pvc.claim_name.clone());
                ("pvc".to_string(), Some(pvc.claim_name.clone()))
            } else if let Some(ref dv) = vol.data_volume {
                has_pvc = true;
                pvc_names.push(dv.name.clone());
                ("data_volume".to_string(), Some(dv.name.clone()))
            } else if vol.cloud_init_no_cloud.is_some() || vol.cloud_init_config_drive.is_some() {
                ("cloud_init".to_string(), None)
            } else if vol.empty_disk.is_some() {
                ("empty_disk".to_string(), None)
            } else {
                ("unknown".to_string(), None)
            };

            // Fetch PVC details if applicable
            let (size, storage_class, access_mode, phase) = if let Some(ref claim) = pvc_claim_name
            {
                self.get_pvc_details(&client, namespace, claim).await
            } else {
                (None, None, None, None)
            };

            volumes.push(VolumeIntelligence {
                name: vol.name.clone(),
                volume_type,
                size,
                storage_class,
                access_mode,
                phase,
                bus,
            });
        }

        // 3. List VirtualMachineSnapshots for this VM
        let (snapshots, snapshot_lineage) =
            self.list_vm_snapshots(&client, namespace, vm_name).await;

        // 4. Calculate storage health
        let mut pvc_bound_count: usize = 0;
        let mut pvc_pending_count: usize = 0;
        let mut pvc_lost_count: usize = 0;
        let mut total_storage_bytes: u64 = 0;

        for vol in &volumes {
            match vol.phase.as_deref() {
                Some("Bound") => pvc_bound_count += 1,
                Some("Pending") => pvc_pending_count += 1,
                Some("Lost") => pvc_lost_count += 1,
                _ => {}
            }

            if let Some(ref size_str) = vol.size {
                total_storage_bytes += parse_storage_size(size_str);
            }
        }

        let overall = if pvc_lost_count > 0 {
            "critical".to_string()
        } else if pvc_pending_count > 0 {
            "degraded".to_string()
        } else {
            "healthy".to_string()
        };

        let total_storage_requested = format_storage_size(total_storage_bytes);

        let storage_health = StorageHealth {
            overall,
            pvc_bound_count,
            pvc_pending_count,
            pvc_lost_count,
            total_storage_requested,
        };

        // 5. Detect issues
        let mut issues: Vec<StorageIssue> = Vec::new();

        for vol in &volumes {
            match vol.phase.as_deref() {
                Some("Pending") => {
                    issues.push(StorageIssue {
                        severity: "warning".to_string(),
                        title: "Volume not bound".to_string(),
                        description: format!(
                            "PVC for volume '{}' is in Pending state. The storage provisioner \
                             may not be able to fulfill the request.",
                            vol.name
                        ),
                        volume: Some(vol.name.clone()),
                    });
                }
                Some("Lost") => {
                    issues.push(StorageIssue {
                        severity: "critical".to_string(),
                        title: "Volume lost".to_string(),
                        description: format!(
                            "PVC for volume '{}' is in Lost state. The underlying \
                             PersistentVolume has been deleted or is no longer available.",
                            vol.name
                        ),
                        volume: Some(vol.name.clone()),
                    });
                }
                _ => {}
            }

            // Check for RWO with a note
            if vol.access_mode.as_deref() == Some("ReadWriteOnce") {
                issues.push(StorageIssue {
                    severity: "info".to_string(),
                    title: "Single-writer volume".to_string(),
                    description: format!(
                        "Volume '{}' uses ReadWriteOnce access mode. It can only be mounted \
                         by a single node, which may prevent live migration.",
                        vol.name
                    ),
                    volume: Some(vol.name.clone()),
                });
            }
        }

        // Container disk without PVC = ephemeral
        if has_container_disk && !has_pvc {
            issues.push(StorageIssue {
                severity: "warning".to_string(),
                title: "Ephemeral storage only".to_string(),
                description:
                    "This VM uses only container disk(s) with no persistent storage. \
                     All data will be lost when the VM is stopped or restarted."
                        .to_string(),
                volume: None,
            });
        }

        // No snapshots
        if snapshots.is_empty() {
            issues.push(StorageIssue {
                severity: "info".to_string(),
                title: "No backup snapshots".to_string(),
                description:
                    "No VirtualMachineSnapshots exist for this VM. Consider creating \
                     a snapshot for disaster recovery purposes."
                        .to_string(),
                volume: None,
            });
        }

        // 6. Generate recommendations
        let mut recommendations: Vec<String> = Vec::new();

        if snapshots.is_empty() {
            recommendations.push(
                "Create a snapshot for disaster recovery".to_string(),
            );
        }

        if pvc_pending_count > 0 {
            recommendations.push(
                "Investigate pending PVCs - check storage class provisioner and available capacity"
                    .to_string(),
            );
        }

        if volumes
            .iter()
            .any(|v| v.access_mode.as_deref() == Some("ReadWriteOnce"))
        {
            recommendations.push(
                "Consider using ReadWriteMany for shared volumes to enable live migration"
                    .to_string(),
            );
        }

        if has_container_disk && !has_pvc {
            recommendations.push(
                "Add persistent storage (PVC) to preserve data across VM restarts".to_string(),
            );
        }

        if pvc_lost_count > 0 {
            recommendations
                .push("Recreate lost PersistentVolumes or restore from backup".to_string());
        }

        Ok(StorageIntelligence {
            vm_name: vm_name.to_string(),
            namespace: namespace.to_string(),
            volumes,
            snapshots,
            snapshot_lineage,
            storage_health,
            issues,
            recommendations,
        })
    }

    /// Fetch PVC details: (size, storage_class, access_mode, phase).
    async fn get_pvc_details(
        &self,
        client: &kube::Client,
        namespace: &str,
        pvc_name: &str,
    ) -> (Option<String>, Option<String>, Option<String>, Option<String>) {
        let pvc_api: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), namespace);

        match pvc_api.get(pvc_name).await {
            Ok(pvc) => {
                let size = pvc
                    .spec
                    .as_ref()
                    .and_then(|s| s.resources.as_ref())
                    .and_then(|r| r.requests.as_ref())
                    .and_then(|req| req.get("storage"))
                    .map(|q| q.0.clone());

                let storage_class = pvc
                    .spec
                    .as_ref()
                    .and_then(|s| s.storage_class_name.clone());

                let access_mode = pvc
                    .spec
                    .as_ref()
                    .and_then(|s| s.access_modes.as_ref())
                    .and_then(|modes| modes.first().cloned());

                let phase = pvc
                    .status
                    .as_ref()
                    .and_then(|s| s.phase.clone());

                (size, storage_class, access_mode, phase)
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to fetch PVC {}/{}: {}",
                    namespace,
                    pvc_name,
                    e
                );
                (None, None, None, None)
            }
        }
    }

    /// List VirtualMachineSnapshots for a VM and build lineage.
    async fn list_vm_snapshots(
        &self,
        client: &kube::Client,
        namespace: &str,
        vm_name: &str,
    ) -> (Vec<SnapshotInfo>, Vec<SnapshotLineageItem>) {
        let api: Api<virt::VirtualMachineSnapshot> = Api::namespaced(client.clone(), namespace);

        let all_snapshots = match api.list(&ListParams::default()).await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!(
                    "Failed to list snapshots in namespace {}: {}",
                    namespace,
                    e
                );
                return (Vec::new(), Vec::new());
            }
        };

        // Filter to snapshots for this VM
        let mut vm_snapshots: Vec<virt::VirtualMachineSnapshot> = all_snapshots
            .into_iter()
            .filter(|s| s.spec.source.name == vm_name)
            .collect();

        // Sort by creation timestamp (chronological)
        vm_snapshots.sort_by(|a, b| {
            let a_time = a
                .metadata
                .creation_timestamp
                .as_ref()
                .map(|t| t.0);
            let b_time = b
                .metadata
                .creation_timestamp
                .as_ref()
                .map(|t| t.0);
            a_time.cmp(&b_time)
        });

        // Build snapshot info list
        let snapshots: Vec<SnapshotInfo> = vm_snapshots
            .iter()
            .map(|s| {
                let name = s
                    .metadata
                    .name
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                let created_at = s
                    .status
                    .as_ref()
                    .and_then(|st| st.creation_time.clone())
                    .or_else(|| {
                        s.metadata
                            .creation_timestamp
                            .as_ref()
                            .map(|t| t.0.to_rfc3339())
                    });
                let ready = s
                    .status
                    .as_ref()
                    .and_then(|st| st.ready_to_use)
                    .unwrap_or(false);

                SnapshotInfo {
                    name,
                    created_at,
                    ready,
                    source_vm: vm_name.to_string(),
                    size_estimate: None,
                }
            })
            .collect();

        // Build lineage: chronological chain where each snapshot's parent is the
        // previous one in time order
        let mut lineage: Vec<SnapshotLineageItem> = Vec::new();
        let mut prev_name: Option<String> = None;

        for snap in &snapshots {
            lineage.push(SnapshotLineageItem {
                name: snap.name.clone(),
                parent: prev_name.clone(),
                created_at: snap.created_at.clone(),
                ready: snap.ready,
            });
            prev_name = Some(snap.name.clone());
        }

        (snapshots, lineage)
    }
}

/// Parse a Kubernetes storage size string (e.g. "10Gi", "500Mi") into bytes.
fn parse_storage_size(size_str: &str) -> u64 {
    let s = size_str.trim();

    if let Some(num) = s.strip_suffix("Ti") {
        num.parse::<u64>().unwrap_or(0) * 1024 * 1024 * 1024 * 1024
    } else if let Some(num) = s.strip_suffix("Gi") {
        num.parse::<u64>().unwrap_or(0) * 1024 * 1024 * 1024
    } else if let Some(num) = s.strip_suffix("Mi") {
        num.parse::<u64>().unwrap_or(0) * 1024 * 1024
    } else if let Some(num) = s.strip_suffix("Ki") {
        num.parse::<u64>().unwrap_or(0) * 1024
    } else if let Some(num) = s.strip_suffix('T') {
        num.parse::<u64>().unwrap_or(0) * 1_000_000_000_000
    } else if let Some(num) = s.strip_suffix('G') {
        num.parse::<u64>().unwrap_or(0) * 1_000_000_000
    } else if let Some(num) = s.strip_suffix('M') {
        num.parse::<u64>().unwrap_or(0) * 1_000_000
    } else if let Some(num) = s.strip_suffix('K') {
        num.parse::<u64>().unwrap_or(0) * 1_000
    } else {
        s.parse::<u64>().unwrap_or(0)
    }
}

/// Format bytes into a human-readable storage size string.
fn format_storage_size(bytes: u64) -> String {
    if bytes == 0 {
        return "0".to_string();
    }
    if bytes >= 1024 * 1024 * 1024 * 1024 {
        format!("{}Ti", bytes / (1024 * 1024 * 1024 * 1024))
    } else if bytes >= 1024 * 1024 * 1024 {
        format!("{}Gi", bytes / (1024 * 1024 * 1024))
    } else if bytes >= 1024 * 1024 {
        format!("{}Mi", bytes / (1024 * 1024))
    } else if bytes >= 1024 {
        format!("{}Ki", bytes / 1024)
    } else {
        format!("{}B", bytes)
    }
}
