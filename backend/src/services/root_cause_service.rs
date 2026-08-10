// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use crate::services::event_service::{EventService, K8sEvent};
use chrono::{DateTime, Utc};
use k8s_openapi::api::core::v1::{Node, PersistentVolumeClaim, Pod};
use kube::api::ListParams;
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootCauseAnalysis {
    pub vm_name: String,
    pub namespace: String,
    pub summary: String,
    pub root_cause: Option<String>,
    pub confidence: f64,
    pub event_chain: Vec<EventChainItem>,
    pub pod_diagnosis: Option<PodDiagnosis>,
    pub node_diagnosis: Option<NodeDiagnosis>,
    pub storage_diagnosis: Option<StorageDiagnosis>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventChainItem {
    pub timestamp: Option<DateTime<Utc>>,
    pub event_type: String,
    pub reason: String,
    pub message: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodDiagnosis {
    pub pod_name: String,
    pub phase: String,
    pub container_statuses: Vec<ContainerDiagnosis>,
    pub restart_count: i32,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerDiagnosis {
    pub name: String,
    pub state: String,
    pub reason: Option<String>,
    pub message: Option<String>,
    pub restart_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDiagnosis {
    pub node_name: String,
    pub conditions: Vec<NodeConditionInfo>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConditionInfo {
    pub condition_type: String,
    pub status: String,
    pub reason: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDiagnosis {
    pub volumes: Vec<VolumeDiagnosis>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeDiagnosis {
    pub name: String,
    pub status: String,
    pub storage_class: Option<String>,
    pub issue: Option<String>,
}

pub struct RootCauseService {
    kube: ClusterKube,
}

impl RootCauseService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Perform full root cause analysis for a VM.
    pub async fn analyze(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        event_service: &EventService,
    ) -> Result<RootCauseAnalysis> {
        let client = self.kube.client(cluster_id).await?;

        let events = event_service
            .get_vm_events(cluster_id, namespace, vm_name)
            .await
            .unwrap_or_default();

        let event_chain = self.build_event_chain(&events);

        let pod_api: Api<Pod> = Api::namespaced(client.clone(), namespace);
        crate::routes::validate_selector_value(vm_name, "VM name")?;
        let lp =
            ListParams::default().labels(&format!("kubevirt.io/domain={}", vm_name));
        let pods = match pod_api.list(&lp).await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!("Failed to list pods for VM {}: {}", vm_name, e);
                Vec::new()
            }
        };
        let pod = pods.into_iter().next();

        // 4. Analyze pod
        let pod_diagnosis = pod.as_ref().map(|p| self.diagnose_pod(p));

        // 5. Analyze node (if pod is scheduled)
        let node_name = pod
            .as_ref()
            .and_then(|p| p.spec.as_ref())
            .and_then(|s| s.node_name.clone());

        let node_diagnosis = if let Some(ref nn) = node_name {
            self.diagnose_node(&client, nn).await
        } else {
            None
        };

        // 6. Analyze storage (PVCs referenced by the VM)
        let storage_diagnosis = self.diagnose_storage(&client, namespace, vm_name).await;

        // 7. Apply heuristic rules
        let mut signals: Vec<(String, f64)> = Vec::new();
        let mut recommendations: Vec<String> = Vec::new();

        // Event-based signals
        self.analyze_event_signals(&events, &mut signals, &mut recommendations);

        // Pod-based signals
        if let Some(ref diag) = pod_diagnosis {
            self.analyze_pod_signals(diag, &mut signals, &mut recommendations);
        }

        // Node-based signals
        if let Some(ref diag) = node_diagnosis {
            self.analyze_node_signals(diag, &mut signals, &mut recommendations);
        }

        // Storage-based signals
        if let Some(ref diag) = storage_diagnosis {
            self.analyze_storage_signals(diag, &mut signals, &mut recommendations);
        }

        // Calculate root cause and confidence
        let (root_cause, confidence) = self.determine_root_cause(&signals);

        // Build summary
        let summary = self.build_summary(
            vm_name,
            &root_cause,
            &pod_diagnosis,
            &node_diagnosis,
            &storage_diagnosis,
        );

        // Deduplicate recommendations (sort first — dedup only removes consecutive duplicates)
        recommendations.sort();
        recommendations.dedup();

        Ok(RootCauseAnalysis {
            vm_name: vm_name.to_string(),
            namespace: namespace.to_string(),
            summary,
            root_cause,
            confidence,
            event_chain,
            pod_diagnosis,
            node_diagnosis,
            storage_diagnosis,
            recommendations,
        })
    }

    fn build_event_chain(&self, events: &[K8sEvent]) -> Vec<EventChainItem> {
        let mut chain: Vec<EventChainItem> = events
            .iter()
            .map(|e| EventChainItem {
                timestamp: e.last_timestamp,
                event_type: e.event_type.clone().unwrap_or_default(),
                reason: e.reason.clone().unwrap_or_default(),
                message: e.message.clone().unwrap_or_default(),
                source: e.source_component.clone().unwrap_or_default(),
            })
            .collect();

        // Sort chronologically (oldest first)
        chain.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        chain
    }

    fn diagnose_pod(&self, pod: &Pod) -> PodDiagnosis {
        let pod_name = pod.metadata.name.as_deref().unwrap_or("unknown").to_string();
        let phase = pod
            .status
            .as_ref()
            .and_then(|s| s.phase.as_deref())
            .unwrap_or("Unknown")
            .to_string();

        let mut container_diags: Vec<ContainerDiagnosis> = Vec::new();
        let mut total_restarts: i32 = 0;
        let mut issues: Vec<String> = Vec::new();

        if let Some(status) = &pod.status {
            if let Some(container_statuses) = &status.container_statuses {
                for cs in container_statuses {
                    let restart_count = cs.restart_count;
                    total_restarts += restart_count;

                    let (state_str, reason, message) = if let Some(state) = &cs.state {
                        if let Some(running) = &state.running {
                            (
                                "running".to_string(),
                                None,
                                running
                                    .started_at
                                    .as_ref()
                                    .map(|t| format!("Started at {}", t.0)),
                            )
                        } else if let Some(waiting) = &state.waiting {
                            let r = waiting.reason.clone();
                            let m = waiting.message.clone();

                            // Flag known issues
                            if let Some(ref reason) = r {
                                match reason.as_str() {
                                    "CrashLoopBackOff" => {
                                        issues.push(format!(
                                            "Container {} is in CrashLoopBackOff",
                                            cs.name
                                        ));
                                    }
                                    "ImagePullBackOff" | "ErrImagePull" => {
                                        issues.push(format!(
                                            "Container {} cannot pull image",
                                            cs.name
                                        ));
                                    }
                                    "CreateContainerConfigError" => {
                                        issues.push(format!(
                                            "Container {} has config error",
                                            cs.name
                                        ));
                                    }
                                    _ => {}
                                }
                            }

                            ("waiting".to_string(), r, m)
                        } else if let Some(terminated) = &state.terminated {
                            let r = terminated.reason.clone();
                            let m = terminated.message.clone();

                            if r.as_deref() == Some("OOMKilled") {
                                issues.push(format!(
                                    "Container {} was OOM killed",
                                    cs.name
                                ));
                            }

                            ("terminated".to_string(), r, m)
                        } else {
                            ("unknown".to_string(), None, None)
                        }
                    } else {
                        ("unknown".to_string(), None, None)
                    };

                    if restart_count > 5 {
                        issues.push(format!(
                            "Container {} has excessive restarts ({})",
                            cs.name, restart_count
                        ));
                    }

                    container_diags.push(ContainerDiagnosis {
                        name: cs.name.clone(),
                        state: state_str,
                        reason,
                        message,
                        restart_count,
                    });
                }
            }

            // Check init container statuses
            if let Some(init_statuses) = &status.init_container_statuses {
                for cs in init_statuses {
                    if let Some(state) = &cs.state {
                        if let Some(waiting) = &state.waiting {
                            if let Some(reason) = &waiting.reason {
                                issues.push(format!(
                                    "Init container {} stuck: {}",
                                    cs.name, reason
                                ));
                            }
                        }
                    }
                }
            }
        }

        PodDiagnosis {
            pod_name,
            phase,
            container_statuses: container_diags,
            restart_count: total_restarts,
            issues,
        }
    }

    async fn diagnose_node(&self, client: &Client, node_name: &str) -> Option<NodeDiagnosis> {
        let node_api: Api<Node> = Api::all(client.clone());
        let node = match node_api.get(node_name).await {
            Ok(n) => n,
            Err(e) => {
                tracing::warn!("Failed to fetch node {}: {}", node_name, e);
                return None;
            }
        };

        let mut conditions_info: Vec<NodeConditionInfo> = Vec::new();
        let mut issues: Vec<String> = Vec::new();

        if let Some(status) = &node.status {
            if let Some(conditions) = &status.conditions {
                for cond in conditions {
                    let info = NodeConditionInfo {
                        condition_type: cond.type_.clone(),
                        status: cond.status.clone(),
                        reason: cond.reason.clone(),
                        message: cond.message.clone(),
                    };

                    // Detect problematic conditions
                    match cond.type_.as_str() {
                        "Ready" if cond.status != "True" => {
                            issues.push(format!(
                                "Node is not ready: {}",
                                cond.message.as_deref().unwrap_or("unknown reason")
                            ));
                        }
                        "MemoryPressure" if cond.status == "True" => {
                            issues.push("Node is under memory pressure".to_string());
                        }
                        "DiskPressure" if cond.status == "True" => {
                            issues.push("Node is under disk pressure".to_string());
                        }
                        "PIDPressure" if cond.status == "True" => {
                            issues.push("Node is under PID pressure".to_string());
                        }
                        "NetworkUnavailable" if cond.status == "True" => {
                            issues.push("Node network is unavailable".to_string());
                        }
                        _ => {}
                    }

                    conditions_info.push(info);
                }
            }
        }

        Some(NodeDiagnosis {
            node_name: node_name.to_string(),
            conditions: conditions_info,
            issues,
        })
    }

    async fn diagnose_storage(
        &self,
        client: &Client,
        namespace: &str,
        vm_name: &str,
    ) -> Option<StorageDiagnosis> {
        let pvc_api: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), namespace);
        let lp = ListParams::default();
        let pvcs = match pvc_api.list(&lp).await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!("Failed to list PVCs in namespace {}: {}", namespace, e);
                return None;
            }
        };

        // Filter PVCs that might belong to this VM (by name convention or labels)
        let vm_pvcs: Vec<&PersistentVolumeClaim> = pvcs
            .iter()
            .filter(|pvc| {
                let pvc_name = pvc.metadata.name.as_deref().unwrap_or("");
                // Common naming convention: vm-name-disk, vm-name-rootdisk, etc.
                pvc_name.starts_with(vm_name)
                    || pvc
                        .metadata
                        .labels
                        .as_ref()
                        .and_then(|l| l.get("kubevirt.io/domain"))
                        .map(|v| v == vm_name)
                        .unwrap_or(false)
            })
            .collect();

        if vm_pvcs.is_empty() {
            return None;
        }

        let mut volumes: Vec<VolumeDiagnosis> = Vec::new();
        let mut issues: Vec<String> = Vec::new();

        for pvc in &vm_pvcs {
            let pvc_name = pvc.metadata.name.as_deref().unwrap_or("unknown");
            let phase = pvc
                .status
                .as_ref()
                .and_then(|s| s.phase.as_deref())
                .unwrap_or("Unknown");
            let storage_class = pvc
                .spec
                .as_ref()
                .and_then(|s| s.storage_class_name.clone());

            let issue = match phase {
                "Pending" => {
                    let msg = format!("PVC {} is pending - not yet bound", pvc_name);
                    issues.push(msg.clone());
                    Some(msg)
                }
                "Lost" => {
                    let msg =
                        format!("PVC {} is lost - underlying PV deleted", pvc_name);
                    issues.push(msg.clone());
                    Some(msg)
                }
                "Bound" => None,
                other => {
                    let msg = format!("PVC {} in unexpected phase: {}", pvc_name, other);
                    issues.push(msg.clone());
                    Some(msg)
                }
            };

            volumes.push(VolumeDiagnosis {
                name: pvc_name.to_string(),
                status: phase.to_string(),
                storage_class,
                issue,
            });
        }

        Some(StorageDiagnosis { volumes, issues })
    }

    fn analyze_event_signals(
        &self,
        events: &[K8sEvent],
        signals: &mut Vec<(String, f64)>,
        recommendations: &mut Vec<String>,
    ) {
        for event in events.iter().take(20) {
            let reason = event.reason.as_deref().unwrap_or("");
            let message = event.message.as_deref().unwrap_or("");

            match reason {
                "FailedScheduling" => {
                    if message.contains("insufficient memory") {
                        signals.push((
                            "Insufficient memory for scheduling".to_string(),
                            0.9,
                        ));
                        recommendations.push(
                            "Reduce VM memory request or add more nodes with available memory"
                                .to_string(),
                        );
                    } else if message.contains("insufficient cpu") {
                        signals.push((
                            "Insufficient CPU for scheduling".to_string(),
                            0.9,
                        ));
                        recommendations.push(
                            "Reduce VM CPU request or add more nodes with available CPU"
                                .to_string(),
                        );
                    } else {
                        signals.push((
                            format!("Scheduling failure: {}", message),
                            0.8,
                        ));
                        recommendations.push(
                            "Check cluster capacity and node taints/tolerations"
                                .to_string(),
                        );
                    }
                }
                "FailedCreate" => {
                    signals.push((
                        format!("Failed to create: {}", message),
                        0.85,
                    ));
                    recommendations.push(
                        "Check KubeVirt operator logs and RBAC permissions".to_string(),
                    );
                }
                "FailedMount" | "FailedAttachVolume" => {
                    signals.push((
                        format!("Volume issue: {}", message),
                        0.85,
                    ));
                    recommendations.push(
                        "Check PVC status, storage class availability, and CSI driver health"
                            .to_string(),
                    );
                }
                "Stopped" if message.to_lowercase().contains("crash") => {
                    signals.push((
                        format!("VM crashed: {}", message),
                        0.9,
                    ));
                    recommendations.push(
                        "Check guest OS logs and virt-launcher pod logs for the crash cause; review recent config or resource changes"
                            .to_string(),
                    );
                }
                _ => {}
            }
        }
    }

    fn analyze_pod_signals(
        &self,
        diag: &PodDiagnosis,
        signals: &mut Vec<(String, f64)>,
        recommendations: &mut Vec<String>,
    ) {
        for issue in &diag.issues {
            if issue.contains("CrashLoopBackOff") {
                signals.push(("Pod in CrashLoopBackOff".to_string(), 0.9));
                recommendations.push(
                    "Check virt-launcher container logs for crash details".to_string(),
                );
            } else if issue.contains("OOM killed") {
                signals.push((
                    "Container OOM killed".to_string(),
                    0.95,
                ));
                recommendations.push(
                    "Increase VM memory allocation or reduce workload memory usage"
                        .to_string(),
                );
            } else if issue.contains("cannot pull image") {
                signals.push((
                    "Image pull failure".to_string(),
                    0.9,
                ));
                recommendations.push(
                    "Verify container image reference and registry credentials"
                        .to_string(),
                );
            } else if issue.contains("excessive restarts") {
                signals.push((
                    "Excessive container restarts".to_string(),
                    0.7,
                ));
                recommendations.push(
                    "Investigate virt-launcher restart cause via pod logs".to_string(),
                );
            }
        }
    }

    fn analyze_node_signals(
        &self,
        diag: &NodeDiagnosis,
        signals: &mut Vec<(String, f64)>,
        recommendations: &mut Vec<String>,
    ) {
        for issue in &diag.issues {
            if issue.contains("not ready") {
                signals.push(("Node not ready".to_string(), 0.85));
                recommendations.push(
                    "Investigate node health; consider migrating VM to a healthy node"
                        .to_string(),
                );
            } else if issue.contains("memory pressure") {
                signals.push((
                    "Node under memory pressure".to_string(),
                    0.7,
                ));
                recommendations.push(
                    "Consider migrating VM to a node with more available memory"
                        .to_string(),
                );
            } else if issue.contains("disk pressure") {
                signals.push((
                    "Node under disk pressure".to_string(),
                    0.7,
                ));
                recommendations.push(
                    "Free disk space on the node or migrate the VM".to_string(),
                );
            }
        }
    }

    fn analyze_storage_signals(
        &self,
        diag: &StorageDiagnosis,
        signals: &mut Vec<(String, f64)>,
        recommendations: &mut Vec<String>,
    ) {
        for issue in &diag.issues {
            if issue.contains("pending") {
                signals.push(("PVC pending - not bound".to_string(), 0.8));
                recommendations.push(
                    "Check storage class provisioner and available PVs".to_string(),
                );
            } else if issue.contains("lost") {
                signals.push((
                    "PVC lost - PV deleted".to_string(),
                    0.9,
                ));
                recommendations.push(
                    "Recreate the PV or restore from backup".to_string(),
                );
            }
        }
    }

    fn determine_root_cause(
        &self,
        signals: &[(String, f64)],
    ) -> (Option<String>, f64) {
        if signals.is_empty() {
            return (None, 0.0);
        }

        // Pick the signal with highest confidence
        let best = signals
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        match best {
            Some((cause, confidence)) => (Some(cause.clone()), *confidence),
            None => (None, 0.0),
        }
    }

    fn build_summary(
        &self,
        vm_name: &str,
        root_cause: &Option<String>,
        pod_diagnosis: &Option<PodDiagnosis>,
        node_diagnosis: &Option<NodeDiagnosis>,
        storage_diagnosis: &Option<StorageDiagnosis>,
    ) -> String {
        let mut parts: Vec<String> = Vec::new();

        if let Some(cause) = root_cause {
            parts.push(format!("Root cause: {}", cause));
        }

        if let Some(pod) = pod_diagnosis {
            if !pod.issues.is_empty() {
                parts.push(format!(
                    "Pod issues: {}",
                    pod.issues.join(", ")
                ));
            }
        }

        if let Some(node) = node_diagnosis {
            if !node.issues.is_empty() {
                parts.push(format!(
                    "Node issues: {}",
                    node.issues.join(", ")
                ));
            }
        }

        if let Some(storage) = storage_diagnosis {
            if !storage.issues.is_empty() {
                parts.push(format!(
                    "Storage issues: {}",
                    storage.issues.join(", ")
                ));
            }
        }

        if parts.is_empty() {
            format!("No issues detected for VM {}", vm_name)
        } else {
            parts.join(". ")
        }
    }
}
