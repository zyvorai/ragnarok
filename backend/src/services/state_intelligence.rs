// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::models::VmStatus;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use crate::services::event_service::K8sEvent;
use chrono::{DateTime, Utc};
use k8s_openapi::api::core::v1::{Node, Pod};
use kube::api::ListParams;
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateIntelligence {
    pub status: String,
    pub reason: String,
    pub reason_code: String,
    pub severity: String,
    pub contributing_factors: Vec<ContributingFactor>,
    pub last_transition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributingFactor {
    pub source: String,
    pub message: String,
    pub timestamp: Option<DateTime<Utc>>,
}

pub struct StateIntelligenceService {
    kube: ClusterKube,
}

impl StateIntelligenceService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Lightweight analysis using only VMI phase/conditions already available.
    /// No extra API calls -- suitable for embedding in list/get responses.
    pub fn analyze_lightweight(
        status: &VmStatus,
        vmi_phase: Option<&str>,
        vmi_conditions: Option<&[(String, String)]>,
    ) -> StateIntelligence {
        let (reason, reason_code, severity) = match status {
            VmStatus::Running => {
                let mut reason = "Running normally".to_string();
                let mut code = "running_ok".to_string();
                let mut sev = "info".to_string();

                // Check VMI conditions for extra detail
                if let Some(conditions) = vmi_conditions {
                    for (ctype, cstatus) in conditions {
                        if ctype == "LiveMigratable" && cstatus == "False" {
                            reason = "Running (not live-migratable)".to_string();
                            code = "running_not_migratable".to_string();
                            sev = "warning".to_string();
                        }
                        if ctype == "AgentConnected" && cstatus == "False" {
                            reason = "Running (guest agent not connected)".to_string();
                            code = "running_no_agent".to_string();
                            // keep info severity -- agent is optional
                        }
                    }
                }

                (reason, code, sev)
            }
            VmStatus::Paused => (
                "Paused by user".to_string(),
                "paused_user".to_string(),
                "info".to_string(),
            ),
            VmStatus::Starting => {
                let reason = match vmi_phase {
                    Some("Scheduling") => "Starting - scheduling on node".to_string(),
                    Some("Pending") => "Starting - waiting for resources".to_string(),
                    _ => "Starting - waiting for VMI".to_string(),
                };
                (reason, "starting".to_string(), "warning".to_string())
            }
            VmStatus::Stopping => (
                "Stopping - shutting down gracefully".to_string(),
                "stopping".to_string(),
                "info".to_string(),
            ),
            VmStatus::Stopped => (
                "Stopped".to_string(),
                "stopped".to_string(),
                "info".to_string(),
            ),
            VmStatus::Failed => (
                "Failed - see root cause analysis".to_string(),
                "failed".to_string(),
                "critical".to_string(),
            ),
            VmStatus::Unknown => (
                "Unknown state".to_string(),
                "unknown".to_string(),
                "warning".to_string(),
            ),
        };

        StateIntelligence {
            status: format!("{:?}", status).to_lowercase(),
            reason,
            reason_code,
            severity,
            contributing_factors: Vec::new(),
            last_transition: None,
        }
    }

    /// Full analysis with events, pod status, and node conditions.
    /// Makes additional API calls -- used by the dedicated /state endpoint.
    pub async fn analyze_full(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        events: &[K8sEvent],
    ) -> Result<StateIntelligence> {
        let client = self.kube.client(cluster_id).await?;
        let mut factors: Vec<ContributingFactor> = Vec::new();
        let mut reason_parts: Vec<String> = Vec::new();
        let mut severity = "info".to_string();
        let mut reason_code = "unknown".to_string();

        // 1. Analyze events
        let event_analysis = Self::analyze_events(events);
        factors.extend(event_analysis.factors);
        if let Some(r) = &event_analysis.primary_reason {
            reason_parts.push(r.clone());
        }
        if event_analysis.severity_level > severity_level(&severity) {
            severity = event_analysis.severity.clone();
        }
        if !event_analysis.reason_code.is_empty() {
            reason_code = event_analysis.reason_code.clone();
        }

        // 2. Check pod statuses
        let pod_analysis = self.analyze_pods(&client, namespace, name).await;
        factors.extend(pod_analysis.factors);
        if let Some(r) = &pod_analysis.primary_reason {
            reason_parts.push(r.clone());
        }
        if pod_analysis.severity_level > severity_level(&severity) {
            severity = pod_analysis.severity.clone();
        }
        if !pod_analysis.reason_code.is_empty() {
            reason_code = pod_analysis.reason_code.clone();
        }

        // 3. Check node conditions
        let node_analysis = self.analyze_node(&client, namespace, name).await;
        factors.extend(node_analysis.factors);
        if let Some(r) = &node_analysis.primary_reason {
            reason_parts.push(r.clone());
        }
        if node_analysis.severity_level > severity_level(&severity) {
            severity = node_analysis.severity.clone();
        }

        // Build final reason string
        let reason = if reason_parts.is_empty() {
            "No issues detected".to_string()
        } else {
            reason_parts.join("; ")
        };

        let last_transition = events
            .first()
            .and_then(|e| e.last_timestamp)
            .map(|t| t.to_rfc3339());

        // Derive status from the most critical factor
        let status = if severity == "critical" {
            "failed".to_string()
        } else if severity == "warning" {
            "degraded".to_string()
        } else {
            "healthy".to_string()
        };

        Ok(StateIntelligence {
            status,
            reason,
            reason_code,
            severity,
            contributing_factors: factors,
            last_transition,
        })
    }

    fn analyze_events(events: &[K8sEvent]) -> AnalysisResult {
        let mut result = AnalysisResult::default();

        let critical_reasons = [
            "FailedScheduling",
            "FailedCreate",
            "OOMKilled",
            "Killing",
            "NodeNotReady",
        ];
        let warning_reasons = ["BackOff", "Unhealthy", "FailedMount", "FailedAttachVolume"];
        let info_reasons = ["SuccessfulCreate", "Started", "Pulled", "Created"];

        for event in events.iter().take(20) {
            let reason = event.reason.as_deref().unwrap_or("");
            let message = event.message.as_deref().unwrap_or("");
            let event_type = event.event_type.as_deref().unwrap_or("Normal");

            if critical_reasons.iter().any(|r| reason.contains(r)) {
                result.factors.push(ContributingFactor {
                    source: "event".to_string(),
                    message: format!("{}: {}", reason, message),
                    timestamp: event.last_timestamp,
                });
                if result.severity_level < 3 {
                    result.severity = "critical".to_string();
                    result.severity_level = 3;
                    result.reason_code = reason_to_code(reason);
                    result.primary_reason = Some(format!("{} ({})", reason, message));
                }
            } else if warning_reasons.iter().any(|r| reason.contains(r))
                || event_type == "Warning"
            {
                result.factors.push(ContributingFactor {
                    source: "event".to_string(),
                    message: format!("{}: {}", reason, message),
                    timestamp: event.last_timestamp,
                });
                if result.severity_level < 2 {
                    result.severity = "warning".to_string();
                    result.severity_level = 2;
                    result.reason_code = reason_to_code(reason);
                    result.primary_reason = Some(format!("{} ({})", reason, message));
                }
            } else if info_reasons.iter().any(|r| reason.contains(r)) {
                result.factors.push(ContributingFactor {
                    source: "event".to_string(),
                    message: format!("{}: {}", reason, message),
                    timestamp: event.last_timestamp,
                });
            }
        }

        result
    }

    async fn analyze_pods(
        &self,
        client: &Client,
        namespace: &str,
        vm_name: &str,
    ) -> AnalysisResult {
        let mut result = AnalysisResult::default();

        let api: Api<Pod> = Api::namespaced(client.clone(), namespace);
        if crate::routes::validate_selector_value(vm_name, "VM name").is_err() {
            return result;
        }
        let lp = ListParams::default()
            .labels(&format!("kubevirt.io/domain={}", vm_name));

        let pods = match api.list(&lp).await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!("Failed to list pods for VM {}: {}", vm_name, e);
                return result;
            }
        };

        for pod in &pods {
            let pod_name = pod.metadata.name.as_deref().unwrap_or("unknown");

            if let Some(status) = &pod.status {
                let phase = status.phase.as_deref().unwrap_or("Unknown");

                // Check container statuses for problems
                if let Some(container_statuses) = &status.container_statuses {
                    for cs in container_statuses {
                        let restart_count = cs.restart_count;
                        let container_name = &cs.name;

                        if restart_count > 5 {
                            result.factors.push(ContributingFactor {
                                source: "pod".to_string(),
                                message: format!(
                                    "Container {} in pod {} has {} restarts",
                                    container_name, pod_name, restart_count
                                ),
                                timestamp: None,
                            });
                            if result.severity_level < 2 {
                                result.severity = "warning".to_string();
                                result.severity_level = 2;
                                result.reason_code = "container_restarts".to_string();
                                result.primary_reason = Some(format!(
                                    "Container {} restarting (count: {})",
                                    container_name, restart_count
                                ));
                            }
                        }

                        // Check waiting state
                        if let Some(state) = &cs.state {
                            if let Some(waiting) = &state.waiting {
                                let wait_reason =
                                    waiting.reason.as_deref().unwrap_or("Unknown");
                                let wait_message =
                                    waiting.message.as_deref().unwrap_or("");

                                match wait_reason {
                                    "CrashLoopBackOff" => {
                                        result.factors.push(ContributingFactor {
                                            source: "pod".to_string(),
                                            message: format!(
                                                "Container {} in CrashLoopBackOff: {}",
                                                container_name, wait_message
                                            ),
                                            timestamp: None,
                                        });
                                        result.severity = "critical".to_string();
                                        result.severity_level = 3;
                                        result.reason_code =
                                            "crash_loop_backoff".to_string();
                                        result.primary_reason = Some(format!(
                                            "CrashLoopBackOff on container {}",
                                            container_name
                                        ));
                                    }
                                    "ImagePullBackOff" | "ErrImagePull" => {
                                        result.factors.push(ContributingFactor {
                                            source: "pod".to_string(),
                                            message: format!(
                                                "Container {} image pull failure: {}",
                                                container_name, wait_message
                                            ),
                                            timestamp: None,
                                        });
                                        result.severity = "critical".to_string();
                                        result.severity_level = 3;
                                        result.reason_code =
                                            "image_pull_failure".to_string();
                                        result.primary_reason = Some(format!(
                                            "Image pull failed for {}",
                                            container_name
                                        ));
                                    }
                                    _ => {
                                        result.factors.push(ContributingFactor {
                                            source: "pod".to_string(),
                                            message: format!(
                                                "Container {} waiting: {} - {}",
                                                container_name,
                                                wait_reason,
                                                wait_message
                                            ),
                                            timestamp: None,
                                        });
                                    }
                                }
                            }

                            // Check terminated state for OOMKilled
                            if let Some(terminated) = &state.terminated {
                                let term_reason =
                                    terminated.reason.as_deref().unwrap_or("Unknown");
                                if term_reason == "OOMKilled" {
                                    result.factors.push(ContributingFactor {
                                        source: "pod".to_string(),
                                        message: format!(
                                            "Container {} was OOM killed",
                                            container_name
                                        ),
                                        timestamp: None,
                                    });
                                    result.severity = "critical".to_string();
                                    result.severity_level = 3;
                                    result.reason_code = "oom_killed".to_string();
                                    result.primary_reason = Some(
                                        "OOM killed - exceeded memory limits".to_string(),
                                    );
                                }
                            }
                        }
                    }
                }

                // Pod-level phase check
                if phase == "Failed" {
                    let msg = status
                        .message
                        .as_deref()
                        .unwrap_or("No details available");
                    result.factors.push(ContributingFactor {
                        source: "pod".to_string(),
                        message: format!("Pod {} failed: {}", pod_name, msg),
                        timestamp: None,
                    });
                    if result.severity_level < 3 {
                        result.severity = "critical".to_string();
                        result.severity_level = 3;
                        result.reason_code = "pod_failed".to_string();
                        result.primary_reason =
                            Some(format!("Virt-launcher pod failed: {}", msg));
                    }
                }
            }
        }

        result
    }

    async fn analyze_node(
        &self,
        client: &Client,
        namespace: &str,
        vm_name: &str,
    ) -> AnalysisResult {
        let mut result = AnalysisResult::default();

        if crate::routes::validate_selector_value(vm_name, "VM name").is_err() {
            return result;
        }

        let pod_api: Api<Pod> = Api::namespaced(client.clone(), namespace);
        let lp = ListParams::default()
            .labels(&format!("kubevirt.io/domain={}", vm_name));

        let pods = match pod_api.list(&lp).await {
            Ok(list) => list.items,
            Err(_) => return result,
        };

        let node_name = pods
            .first()
            .and_then(|p| p.spec.as_ref())
            .and_then(|s| s.node_name.as_deref());

        let node_name = match node_name {
            Some(n) => n.to_string(),
            None => return result,
        };

        let node_api: Api<Node> = Api::all(client.clone());
        let node = match node_api.get(&node_name).await {
            Ok(n) => n,
            Err(e) => {
                tracing::warn!("Failed to get node {}: {}", node_name, e);
                return result;
            }
        };

        if let Some(status) = &node.status {
            if let Some(conditions) = &status.conditions {
                let pressure_conditions = [
                    ("MemoryPressure", "Node under memory pressure"),
                    ("DiskPressure", "Node under disk pressure"),
                    ("PIDPressure", "Node under PID pressure"),
                    ("NetworkUnavailable", "Node network unavailable"),
                ];

                for (cond_type, description) in &pressure_conditions {
                    if let Some(cond) = conditions.iter().find(|c| c.type_ == *cond_type) {
                        if cond.status == "True" {
                            let msg = cond
                                .message
                                .as_deref()
                                .unwrap_or(*description);
                            result.factors.push(ContributingFactor {
                                source: "node".to_string(),
                                message: format!(
                                    "{} on node {}: {}",
                                    cond_type, node_name, msg
                                ),
                                timestamp: None,
                            });
                            if result.severity_level < 2 {
                                result.severity = "warning".to_string();
                                result.severity_level = 2;
                                result.primary_reason = Some(format!(
                                    "{} on {}",
                                    description, node_name
                                ));
                            }
                        }
                    }
                }

                // Check if node is Ready
                if let Some(ready) = conditions.iter().find(|c| c.type_ == "Ready") {
                    if ready.status != "True" {
                        let msg = ready
                            .message
                            .as_deref()
                            .unwrap_or("Node not ready");
                        result.factors.push(ContributingFactor {
                            source: "node".to_string(),
                            message: format!("Node {} is not ready: {}", node_name, msg),
                            timestamp: None,
                        });
                        result.severity = "critical".to_string();
                        result.severity_level = 3;
                        result.reason_code = "node_not_ready".to_string();
                        result.primary_reason =
                            Some(format!("Node {} is not ready", node_name));
                    }
                }
            }
        }

        result
    }
}

// Internal helper types

struct AnalysisResult {
    factors: Vec<ContributingFactor>,
    primary_reason: Option<String>,
    severity: String,
    severity_level: u8,
    reason_code: String,
}

impl Default for AnalysisResult {
    fn default() -> Self {
        Self {
            factors: Vec::new(),
            primary_reason: None,
            severity: "info".to_string(),
            severity_level: 0,
            reason_code: String::new(),
        }
    }
}

fn severity_level(s: &str) -> u8 {
    match s {
        "critical" => 3,
        "warning" => 2,
        "info" => 1,
        _ => 0,
    }
}

fn reason_to_code(reason: &str) -> String {
    match reason {
        "FailedScheduling" => "failed_scheduling".to_string(),
        "FailedCreate" => "failed_create".to_string(),
        "OOMKilled" => "oom_killed".to_string(),
        "BackOff" => "backoff".to_string(),
        "Killing" => "killing".to_string(),
        "Unhealthy" => "unhealthy".to_string(),
        "NodeNotReady" => "node_not_ready".to_string(),
        "FailedMount" => "failed_mount".to_string(),
        "FailedAttachVolume" => "failed_attach_volume".to_string(),
        other => other.to_lowercase().replace(' ', "_"),
    }
}
