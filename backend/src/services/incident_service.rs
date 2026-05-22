use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt::{VirtualMachine, VirtualMachineInstance};
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use chrono::{DateTime, Utc};
use k8s_openapi::api::core::v1::{Event, Node, PersistentVolumeClaim};
use kube::api::ListParams;
use kube::Api;
use serde::{Deserialize, Serialize};
// tracing::warn available if needed for future diagnostics

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentReport {
    pub active_incidents: Vec<Incident>,
    pub severity: String, // "normal", "degraded", "outage"
    pub affected_vm_count: usize,
    pub total_vm_count: usize,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub id: String,
    pub incident_type: String, // "node_failure", "storage_issue", "network_issue", "mass_vm_failure"
    pub title: String,
    pub description: String,
    pub severity: String, // "critical", "warning", "info"
    pub affected_vms: Vec<String>,
    pub affected_nodes: Vec<String>,
    pub started_at: DateTime<Utc>,
    pub events: Vec<IncidentEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentEvent {
    pub timestamp: DateTime<Utc>,
    pub message: String,
    pub source: String,
}

pub struct IncidentService {
    kube: ClusterKube,
}

impl IncidentService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Generate a deterministic incident ID from type and affected resources.
    /// Uses a fixed-seed hasher for stability across Rust versions and restarts.
    fn incident_id(incident_type: &str, resources: &[String]) -> String {
        // Use DefaultHasher with a fixed initial state via manual SipHash seeding
        // For cross-version stability, we build a simple deterministic hash
        let mut hash: u64 = 0xcbf29ce484222325; // FNV offset basis
        for byte in incident_type.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3); // FNV prime
        }
        for r in resources {
            for byte in r.as_bytes() {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        format!("inc-{:016x}", hash)
    }

    pub async fn detect_incidents(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
    ) -> Result<IncidentReport> {
        let client = self.kube.client(cluster_id).await?;
        let mut incidents: Vec<Incident> = Vec::new();
        let mut all_affected_vms = std::collections::HashSet::new();

        let vm_api: Api<VirtualMachine> = Api::namespaced(client.clone(), namespace);
        let vm_list = vm_api
            .list(&ListParams::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list VMs: {}", e)))?;
        let total_vm_count = vm_list.items.len();

        // Get all VMIs for cross-referencing
        let vmi_api: Api<VirtualMachineInstance> =
            Api::namespaced(client.clone(), namespace);
        let vmi_items = match vmi_api.list(&ListParams::default()).await {
            Ok(list) => list.items,
            Err(_) => Vec::new(),
        };

        // ── 1. Node failures ───────────────────────────────────────────────
        if let Ok(node_incidents) = self.detect_node_failures(&client, &vmi_items).await
        {
            for inc in &node_incidents {
                for vm in &inc.affected_vms {
                    all_affected_vms.insert(vm.clone());
                }
            }
            incidents.extend(node_incidents);
        }

        // ── 2. Storage issues ──────────────────────────────────────────────
        if let Ok(storage_incidents) =
            self.detect_storage_issues(&client, namespace, &vm_list.items).await
        {
            for inc in &storage_incidents {
                for vm in &inc.affected_vms {
                    all_affected_vms.insert(vm.clone());
                }
            }
            incidents.extend(storage_incidents);
        }

        // ── 3. Mass VM failure ─────────────────────────────────────────────
        if let Some(mass_incident) =
            self.detect_mass_vm_failure(&vm_list.items)
        {
            for vm in &mass_incident.affected_vms {
                all_affected_vms.insert(vm.clone());
            }
            incidents.push(mass_incident);
        }

        // ── 4. Network issues ──────────────────────────────────────────────
        if let Ok(net_incidents) = self.detect_network_issues(&client, namespace).await
        {
            for inc in &net_incidents {
                for vm in &inc.affected_vms {
                    all_affected_vms.insert(vm.clone());
                }
            }
            incidents.extend(net_incidents);
        }

        // Determine overall severity
        let severity = if incidents.iter().any(|i| i.severity == "critical") {
            "outage"
        } else if incidents.iter().any(|i| i.severity == "warning") {
            "degraded"
        } else {
            "normal"
        }
        .to_string();

        Ok(IncidentReport {
            active_incidents: incidents,
            severity,
            affected_vm_count: all_affected_vms.len(),
            total_vm_count,
            checked_at: Utc::now(),
        })
    }

    /// Detect nodes with Ready=False and find VMs running on them
    async fn detect_node_failures(
        &self,
        client: &kube::Client,
        vmis: &[VirtualMachineInstance],
    ) -> Result<Vec<Incident>> {
        let node_api: Api<Node> = Api::all(client.clone());
        let nodes = node_api
            .list(&ListParams::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list nodes: {}", e)))?;

        let mut incidents = Vec::new();

        for node in &nodes.items {
            let node_name = node
                .metadata
                .name
                .as_deref()
                .unwrap_or("unknown");

            // Check if Ready condition is False
            let is_unhealthy = node
                .status
                .as_ref()
                .and_then(|s| s.conditions.as_ref())
                .map(|conditions| {
                    conditions.iter().any(|c| {
                        c.type_ == "Ready" && c.status == "False"
                    })
                })
                .unwrap_or(false);

            if !is_unhealthy {
                continue;
            }

            // Find VMs running on this unhealthy node
            let affected_vms: Vec<String> = vmis
                .iter()
                .filter(|vmi| {
                    vmi.status
                        .as_ref()
                        .and_then(|s| s.node_name.as_deref())
                        == Some(node_name)
                })
                .filter_map(|vmi| vmi.metadata.name.clone())
                .collect();

            let mut resources = vec![node_name.to_string()];
            resources.extend(affected_vms.clone());

            incidents.push(Incident {
                id: Self::incident_id("node_failure", &resources),
                incident_type: "node_failure".to_string(),
                title: format!("Node {} is not ready", node_name),
                description: format!(
                    "Node {} has Ready=False. {} VM(s) may be affected.",
                    node_name,
                    affected_vms.len()
                ),
                severity: "critical".to_string(),
                affected_vms,
                affected_nodes: vec![node_name.to_string()],
                started_at: Utc::now(),
                events: Vec::new(),
            });
        }

        Ok(incidents)
    }

    /// Detect PVCs that are not Bound and map them to VMs
    async fn detect_storage_issues(
        &self,
        client: &kube::Client,
        namespace: &str,
        vms: &[VirtualMachine],
    ) -> Result<Vec<Incident>> {
        let pvc_api: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), namespace);
        let pvcs = pvc_api
            .list(&ListParams::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list PVCs: {}", e)))?;

        let mut incidents = Vec::new();
        let mut problem_pvcs: Vec<String> = Vec::new();
        let mut affected_vms: Vec<String> = Vec::new();

        for pvc in &pvcs.items {
            let pvc_name = pvc
                .metadata
                .name
                .as_deref()
                .unwrap_or("unknown");

            let phase = pvc
                .status
                .as_ref()
                .and_then(|s| s.phase.as_deref())
                .unwrap_or("Unknown");

            if phase == "Bound" {
                continue;
            }

            problem_pvcs.push(pvc_name.to_string());

            // Find VMs that reference this PVC
            for vm in vms {
                let vm_name = vm
                    .metadata
                    .name
                    .as_deref()
                    .unwrap_or("unknown");

                let references_pvc = vm
                    .spec
                    .template
                    .spec
                    .volumes
                    .as_ref()
                    .map(|volumes| {
                        volumes.iter().any(|v| {
                            v.persistent_volume_claim
                                .as_ref()
                                .is_some_and(|p| p.claim_name == pvc_name)
                                || v.data_volume
                                    .as_ref()
                                    .is_some_and(|d| d.name == pvc_name)
                        })
                    })
                    .unwrap_or(false);

                if references_pvc && !affected_vms.contains(&vm_name.to_string()) {
                    affected_vms.push(vm_name.to_string());
                }
            }
        }

        if !problem_pvcs.is_empty() {
            let mut resources = problem_pvcs.clone();
            resources.extend(affected_vms.clone());

            incidents.push(Incident {
                id: Self::incident_id("storage_issue", &resources),
                incident_type: "storage_issue".to_string(),
                title: format!(
                    "{} PVC(s) not bound",
                    problem_pvcs.len()
                ),
                description: format!(
                    "PVCs [{}] are not in Bound phase. {} VM(s) may be affected.",
                    problem_pvcs.join(", "),
                    affected_vms.len()
                ),
                severity: "warning".to_string(),
                affected_vms,
                affected_nodes: Vec::new(),
                started_at: Utc::now(),
                events: Vec::new(),
            });
        }

        Ok(incidents)
    }

    /// Detect mass VM failure (> 2 VMs in failed state)
    fn detect_mass_vm_failure(
        &self,
        vms: &[VirtualMachine],
    ) -> Option<Incident> {
        let failed_vms: Vec<String> = vms
            .iter()
            .filter(|vm| {
                // A VM is considered failed if it should be running but isn't ready
                let should_run = vm
                    .spec
                    .running
                    .unwrap_or(false);
                let is_ready = vm
                    .status
                    .as_ref()
                    .and_then(|s| s.ready)
                    .unwrap_or(false);
                let has_failure_condition = vm
                    .status
                    .as_ref()
                    .and_then(|s| s.conditions.as_ref())
                    .map(|conds| {
                        conds.iter().any(|c| {
                            c.type_ == "Failure" && c.status == "True"
                        })
                    })
                    .unwrap_or(false);
                (should_run && !is_ready) || has_failure_condition
            })
            .filter_map(|vm| vm.metadata.name.clone())
            .collect();

        if failed_vms.len() > 2 {
            let resources = failed_vms.clone();
            Some(Incident {
                id: Self::incident_id("mass_vm_failure", &resources),
                incident_type: "mass_vm_failure".to_string(),
                title: format!("{} VMs in failed state", failed_vms.len()),
                description: format!(
                    "Multiple VMs have failed: [{}]. This may indicate a cluster-wide issue.",
                    failed_vms.join(", ")
                ),
                severity: "critical".to_string(),
                affected_vms: failed_vms,
                affected_nodes: Vec::new(),
                started_at: Utc::now(),
                events: Vec::new(),
            })
        } else {
            None
        }
    }

    /// Detect network-related issues from K8s events
    async fn detect_network_issues(
        &self,
        client: &kube::Client,
        namespace: &str,
    ) -> Result<Vec<Incident>> {
        let event_api: Api<Event> = Api::namespaced(client.clone(), namespace);
        let events = event_api
            .list(&ListParams::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list events: {}", e)))?;

        let mut network_warnings: Vec<IncidentEvent> = Vec::new();
        let mut affected_vms: Vec<String> = Vec::new();

        for event in &events.items {
            let event_type = event.type_.as_deref().unwrap_or("");
            let reason = event.reason.as_deref().unwrap_or("");
            let message = event.message.as_deref().unwrap_or("");
            let involved_kind = event
                .involved_object
                .kind
                .as_deref()
                .unwrap_or("");

            // Look for NetworkAttachmentDefinition-related warnings or network errors
            let is_network_issue = event_type == "Warning"
                && (involved_kind == "NetworkAttachmentDefinition"
                    || reason.contains("Network")
                    || reason.contains("network")
                    || message.contains("NetworkAttachmentDefinition")
                    || message.contains("network attachment"));

            if is_network_issue {
                let ts = event
                    .last_timestamp
                    .as_ref()
                    .map(|t| t.0)
                    .unwrap_or_else(Utc::now);

                network_warnings.push(IncidentEvent {
                    timestamp: ts,
                    message: message.to_string(),
                    source: event
                        .source
                        .as_ref()
                        .and_then(|s| s.component.clone())
                        .unwrap_or_else(|| "unknown".to_string()),
                });

                // If the involved object is a VM/VMI, track it
                if involved_kind == "VirtualMachineInstance"
                    || involved_kind == "VirtualMachine"
                {
                    if let Some(name) = &event.involved_object.name {
                        if !affected_vms.contains(name) {
                            affected_vms.push(name.clone());
                        }
                    }
                }
            }
        }

        let mut incidents = Vec::new();
        if !network_warnings.is_empty() {
            let resources: Vec<String> =
                network_warnings.iter().map(|e| e.message.clone()).collect();
            incidents.push(Incident {
                id: Self::incident_id("network_issue", &resources),
                incident_type: "network_issue".to_string(),
                title: format!(
                    "{} network warning(s) detected",
                    network_warnings.len()
                ),
                description: format!(
                    "Network-related warnings found in namespace '{}'. {} VM(s) may be affected.",
                    namespace,
                    affected_vms.len()
                ),
                severity: "warning".to_string(),
                affected_vms,
                affected_nodes: Vec::new(),
                started_at: network_warnings
                    .first()
                    .map(|e| e.timestamp)
                    .unwrap_or_else(Utc::now),
                events: network_warnings,
            });
        }

        Ok(incidents)
    }
}
