// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use chrono::{DateTime, Utc};
use kube::api::PatchParams;
use kube::Api;
use serde::{Deserialize, Serialize};

/// History of changes for a single VM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeHistory {
    pub vm_name: String,
    pub namespace: String,
    pub changes: Vec<ChangeRecord>,
}

/// A single recorded change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRecord {
    pub timestamp: DateTime<Utc>,
    pub changed_by: String,
    pub action: String,
    pub diff: Vec<FieldDiff>,
}

/// A field-level diff entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDiff {
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

/// Drift report comparing current spec against a saved baseline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftReport {
    pub vm_name: String,
    pub namespace: String,
    pub has_drift: bool,
    pub drifts: Vec<FieldDiff>,
    pub baseline_set_at: Option<DateTime<Utc>>,
    pub baseline_set_by: Option<String>,
}

/// Lightweight snapshot of the fields we track for drift detection.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct BaselineSpec {
    pub cpu: String,
    pub memory: String,
    pub running: Option<bool>,
    pub volumes_count: usize,
    pub networks_count: usize,
    pub image: Option<String>,
    pub set_at: DateTime<Utc>,
    pub set_by: String,
}

// Annotation keys
const ANN_LAST_CHANGE_BY: &str = "ragnarok.io/last-change-by";
const ANN_LAST_CHANGE_AT: &str = "ragnarok.io/last-change-at";
const ANN_LAST_CHANGE_ACTION: &str = "ragnarok.io/last-change-action";
const ANN_CHANGE_HISTORY: &str = "ragnarok.io/change-history";
const ANN_BASELINE_SPEC: &str = "ragnarok.io/baseline-spec";

/// Maximum number of change records kept in the annotation history.
const MAX_HISTORY_LEN: usize = 20;

pub struct ChangeTracker {
    kube: ClusterKube,
}

impl ChangeTracker {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Record a change against a VM by patching its annotations.
    pub async fn record_change(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        action: &str,
        changed_by: &str,
    ) -> Result<()> {
        let client = self.kube.client(cluster_id).await?;
        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);

        // Read existing history from annotations
        let vm = api.get(vm_name).await?;
        let annotations = vm.metadata.annotations.as_ref();

        let mut history: Vec<ChangeRecord> = annotations
            .and_then(|a| a.get(ANN_CHANGE_HISTORY))
            .and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default();

        // Build new record (no field-level diff for action-only tracking)
        let record = ChangeRecord {
            timestamp: Utc::now(),
            changed_by: changed_by.to_string(),
            action: action.to_string(),
            diff: Vec::new(),
        };

        history.push(record);

        // Keep only the last MAX_HISTORY_LEN entries
        if history.len() > MAX_HISTORY_LEN {
            let start = history.len() - MAX_HISTORY_LEN;
            history = history[start..].to_vec();
        }

        let history_json = serde_json::to_string(&history)
            .map_err(|e| AppError::Internal(format!("Failed to serialize change history: {}", e)))?;

        let patch = serde_json::json!({
            "metadata": {
                "annotations": {
                    ANN_LAST_CHANGE_BY: changed_by,
                    ANN_LAST_CHANGE_AT: Utc::now().to_rfc3339(),
                    ANN_LAST_CHANGE_ACTION: action,
                    ANN_CHANGE_HISTORY: history_json,
                }
            }
        });

        api.patch(
            vm_name,
            &PatchParams::apply("ragnarok"),
            &kube::api::Patch::Merge(patch),
        )
        .await?;

        tracing::info!(
            "Recorded change on {}/{}: action={} by={}",
            namespace,
            vm_name,
            action,
            changed_by
        );

        Ok(())
    }

    /// Retrieve the change history for a VM from its annotations.
    pub async fn get_change_history(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<ChangeHistory> {
        let client = self.kube.client(cluster_id).await?;
        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        let vm = api.get(vm_name).await?;
        let annotations = vm.metadata.annotations.as_ref();

        let changes: Vec<ChangeRecord> = annotations
            .and_then(|a| a.get(ANN_CHANGE_HISTORY))
            .and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default();

        Ok(ChangeHistory {
            vm_name: vm_name.to_string(),
            namespace: namespace.to_string(),
            changes,
        })
    }

    /// Compare the current VM spec against its saved baseline and return a drift report.
    pub async fn get_drift_report(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<DriftReport> {
        let client = self.kube.client(cluster_id).await?;
        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        let vm = api.get(vm_name).await?;
        let annotations = vm.metadata.annotations.as_ref();

        let baseline: Option<BaselineSpec> = annotations
            .and_then(|a| a.get(ANN_BASELINE_SPEC))
            .and_then(|raw| serde_json::from_str(raw).ok());

        let baseline = match baseline {
            Some(b) => b,
            None => {
                return Ok(DriftReport {
                    vm_name: vm_name.to_string(),
                    namespace: namespace.to_string(),
                    has_drift: false,
                    drifts: Vec::new(),
                    baseline_set_at: None,
                    baseline_set_by: None,
                });
            }
        };

        // Extract current spec values
        let current = Self::snapshot_spec(&vm);
        let mut drifts = Vec::new();

        if current.cpu != baseline.cpu {
            drifts.push(FieldDiff {
                field: "cpu".to_string(),
                old_value: Some(baseline.cpu.clone()),
                new_value: Some(current.cpu.clone()),
            });
        }

        if current.memory != baseline.memory {
            drifts.push(FieldDiff {
                field: "memory".to_string(),
                old_value: Some(baseline.memory.clone()),
                new_value: Some(current.memory.clone()),
            });
        }

        if current.running != baseline.running {
            drifts.push(FieldDiff {
                field: "running".to_string(),
                old_value: Some(format!("{:?}", baseline.running)),
                new_value: Some(format!("{:?}", current.running)),
            });
        }

        if current.volumes_count != baseline.volumes_count {
            drifts.push(FieldDiff {
                field: "volumes_count".to_string(),
                old_value: Some(baseline.volumes_count.to_string()),
                new_value: Some(current.volumes_count.to_string()),
            });
        }

        if current.networks_count != baseline.networks_count {
            drifts.push(FieldDiff {
                field: "networks_count".to_string(),
                old_value: Some(baseline.networks_count.to_string()),
                new_value: Some(current.networks_count.to_string()),
            });
        }

        if current.image != baseline.image {
            drifts.push(FieldDiff {
                field: "image".to_string(),
                old_value: baseline.image.clone(),
                new_value: current.image.clone(),
            });
        }

        Ok(DriftReport {
            vm_name: vm_name.to_string(),
            namespace: namespace.to_string(),
            has_drift: !drifts.is_empty(),
            drifts,
            baseline_set_at: Some(baseline.set_at),
            baseline_set_by: Some(baseline.set_by),
        })
    }

    /// Snapshot the current VM spec into the baseline annotation.
    pub async fn set_baseline(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        set_by: &str,
    ) -> Result<()> {
        let client = self.kube.client(cluster_id).await?;
        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        let vm = api.get(vm_name).await?;

        let mut spec = Self::snapshot_spec(&vm);
        spec.set_at = Utc::now();
        spec.set_by = set_by.to_string();

        let baseline_json = serde_json::to_string(&spec)
            .map_err(|e| AppError::Internal(format!("Failed to serialize baseline spec: {}", e)))?;

        let patch = serde_json::json!({
            "metadata": {
                "annotations": {
                    ANN_BASELINE_SPEC: baseline_json,
                }
            }
        });

        api.patch(
            vm_name,
            &PatchParams::apply("ragnarok"),
            &kube::api::Patch::Merge(patch),
        )
        .await?;

        tracing::info!(
            "Baseline set for {}/{} by {}",
            namespace,
            vm_name,
            set_by
        );

        Ok(())
    }

    /// Extract a lightweight snapshot of the VM spec for baseline/drift comparison.
    fn snapshot_spec(vm: &virt::VirtualMachine) -> BaselineSpec {
        let resources = &vm.spec.template.spec.domain.resources;
        let cpu = if !resources.requests.cpu.is_empty() {
            resources.requests.cpu.clone()
        } else {
            resources
                .limits
                .as_ref()
                .map(|l| l.cpu.clone())
                .unwrap_or_default()
        };
        let memory = if !resources.requests.memory.is_empty() {
            resources.requests.memory.clone()
        } else {
            resources
                .limits
                .as_ref()
                .map(|l| l.memory.clone())
                .unwrap_or_default()
        };
        let volumes_count = vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .map(|v| v.len())
            .unwrap_or(0);
        let networks_count = vm
            .spec
            .template
            .spec
            .networks
            .as_ref()
            .map(|n| n.len())
            .unwrap_or(0);
        let image = vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .and_then(|vols| {
                vols.iter()
                    .find_map(|vol| vol.container_disk.as_ref().map(|cd| cd.image.clone()))
            });

        BaselineSpec {
            cpu,
            memory,
            running: vm.spec.running,
            volumes_count,
            networks_count,
            image,
            set_at: Utc::now(),
            set_by: String::new(),
        }
    }
}
