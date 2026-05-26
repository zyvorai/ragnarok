// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Live migration risk assessment.

use crate::confidential::attestation::AttestationService;
use crate::confidential::cluster_tee::{node_has_label_true, LABEL_SEV, LABEL_SNP, LABEL_TDX};
use crate::confidential::models::ConfidentialTee;
use crate::confidential::network::compute_trust_score;
use crate::error::{AppError, Result};
use crate::intelligence::types::{
    EvidenceRef, ExplainableRecommendation, IntelligenceLabel, MigrationRiskAssessment,
    MigrationRiskLevel, RollbackSafety, SuggestedAction,
};
use crate::kube::virt;
use crate::services::cluster_manager::ClusterManager;
use crate::services::metrics_service::MetricsService;
use crate::services::migration_service::MigrationService;
use k8s_openapi::api::core::v1::Node;
use kube::Api;
use std::sync::Arc;

pub struct MigrationRiskEngine;

impl MigrationRiskEngine {
    pub async fn assess(
        clusters: Arc<ClusterManager>,
        migrations: &MigrationService,
        metrics: &MetricsService,
        cluster_id: Option<&str>,
        namespace: &str,
        vmi_name: &str,
        target_node: Option<&str>,
    ) -> Result<MigrationRiskAssessment> {
        let client = clusters.get_client(cluster_id).await?;
        let vm_id = format!("{}/{}", namespace, vmi_name);

        let vmi_api: Api<virt::VirtualMachineInstance> = Api::namespaced(client.clone(), namespace);
        let vmi = vmi_api.get(vmi_name).await.map_err(|e| {
            AppError::NotFound(format!("VMI {}/{}: {}", namespace, vmi_name, e))
        })?;

        let memory_str = &vmi.spec.domain.resources.requests.memory;
        let memory_gi = parse_memory_gi(memory_str);

        let live_migratable = vmi
            .status
            .as_ref()
            .and_then(|s| s.conditions.as_ref())
            .map(|conds| {
                conds.iter().any(|c| {
                    c.condition_type == "LiveMigratable" && c.status == "True"
                })
            })
            .unwrap_or(false);

        let source_node = vmi
            .status
            .as_ref()
            .and_then(|s| s.node_name.clone());

        let mut evidence = Vec::new();
        let mut risk_score = 0.0_f64;

        if !live_migratable {
            risk_score += 0.4;
            evidence.push(EvidenceRef {
                kind: "vmi".to_string(),
                label: "LiveMigratable".to_string(),
                detail: serde_json::json!({ "status": false }),
            });
        }

        evidence.push(EvidenceRef {
            kind: "vmi".to_string(),
            label: "Memory footprint".to_string(),
            detail: serde_json::json!({ "memory_gi": memory_gi }),
        });

        // In-flight migrations on source node
        let scope = crate::namespace_scope::NamespaceScope::ClusterWide;
        let active_migrations = migrations.list_migrations(cluster_id, scope).await?;
        let in_flight_on_node = if let Some(ref node) = source_node {
            active_migrations
                .iter()
                .filter(|m| {
                    !m.completed
                        && !m.failed
                        && m.source_node.as_deref() == Some(node.as_str())
                })
                .count()
        } else {
            0
        };
        if in_flight_on_node > 0 {
            risk_score += 0.15 * in_flight_on_node.min(3) as f64;
            evidence.push(EvidenceRef {
                kind: "migration".to_string(),
                label: "Concurrent migrations on source node".to_string(),
                detail: serde_json::json!({ "count": in_flight_on_node }),
            });
        }

        // Node pressure
        if let Some(ref node_name) = source_node {
            let node_api: Api<Node> = Api::all(client.clone());
            if let Ok(node) = node_api.get(node_name).await {
                if let Some(alloc) = node.status.as_ref().and_then(|s| s.allocatable.as_ref()) {
                    if let Some(cpu) = alloc.get("cpu") {
                        evidence.push(EvidenceRef {
                            kind: "node".to_string(),
                            label: format!("Source node {} allocatable CPU", node_name),
                            detail: serde_json::json!({ "cpu": cpu.0 }),
                        });
                    }
                }
            }
        }

        if let Some(target) = target_node {
            evidence.push(EvidenceRef {
                kind: "placement".to_string(),
                label: "Target node".to_string(),
                detail: serde_json::json!({ "node": target }),
            });

            // Confidential / TEE trust checks on target node
            let vm_api: Api<virt::VirtualMachine> =
                Api::namespaced(client.clone(), namespace);
            if let Ok(kube_vm) = vm_api.get(vmi_name).await {
                if let Some(conf) =
                    crate::confidential::kubevirt::confidential_from_labels(&kube_vm.metadata)
                {
                    if conf.enabled {
                        let node_api: Api<Node> = Api::all(client.clone());
                        if let Ok(target_node_obj) = node_api.get(target).await {
                            let labels = target_node_obj.metadata.labels.as_ref();
                            let snp = node_has_label_true(labels, LABEL_SNP)
                                || node_has_label_true(labels, "kubevirt.io/sev-snp");
                            let tdx = node_has_label_true(labels, LABEL_TDX);
                            let sev = node_has_label_true(labels, LABEL_SEV);

                            let tee_mismatch = match conf.tee {
                                ConfidentialTee::Tdx => !tdx,
                                ConfidentialTee::SevSnp => !snp,
                                ConfidentialTee::Sev | ConfidentialTee::SevEs => !sev && !snp,
                            };

                            if tee_mismatch {
                                risk_score += 0.35;
                                evidence.push(EvidenceRef {
                                    kind: "confidential".to_string(),
                                    label: "Target TEE mismatch".to_string(),
                                    detail: serde_json::json!({
                                        "required_tee": format!("{:?}", conf.tee),
                                        "target_snp": snp,
                                        "target_tdx": tdx,
                                    }),
                                });
                            }

                            let att = AttestationService::new(crate::confidential::data_dir());
                            let trust = compute_trust_score(
                                vmi_name,
                                att.passed(vmi_name),
                                if conf.enabled { 1 } else { 0 },
                                conf.isolation.debug_allowed,
                                conf.image_digest.as_deref(),
                            );
                            if trust.composite < 0.6 {
                                risk_score += 0.2;
                                evidence.push(EvidenceRef {
                                    kind: "confidential".to_string(),
                                    label: "Low composite trust score".to_string(),
                                    detail: serde_json::json!({ "composite": trust.composite }),
                                });
                            }

                            if conf.attestation.required && !att.passed(vmi_name) {
                                risk_score += 0.15;
                                evidence.push(EvidenceRef {
                                    kind: "confidential".to_string(),
                                    label: "Attestation stale or missing".to_string(),
                                    detail: serde_json::json!({ "vm": vmi_name }),
                                });
                            }
                        }
                    }
                }
            }
        }

        // VM metrics pressure
        if let Ok(vm_metrics) = metrics.get_vm_metrics(vmi_name).await {
            if vm_metrics.cpu_usage_percent > 85.0 {
                risk_score += 0.1;
            }
            evidence.push(EvidenceRef {
                kind: "metrics".to_string(),
                label: "Current CPU usage".to_string(),
                detail: serde_json::json!({ "cpu_percent": vm_metrics.cpu_usage_percent }),
            });
        }

        let risk_level = if risk_score >= 0.5 {
            MigrationRiskLevel::High
        } else if risk_score >= 0.25 {
            MigrationRiskLevel::Medium
        } else {
            MigrationRiskLevel::Low
        };

        // Bandwidth: assume 1 Gbps link, memory copy dominates
        let bandwidth_bps = (memory_gi * 1_073_741_824.0 / 8.0) as u64;
        let link_bps = 1_000_000_000_u64;
        let copy_sec = bandwidth_bps as f64 / link_bps as f64;
        let predicted_downtime = if live_migratable {
            (0.5 + copy_sec * 0.02).min(30.0)
        } else {
            60.0
        };

        let rollback_confidence = if live_migratable { 0.96 } else { 0.5 };

        let mut recommendations = vec![ExplainableRecommendation {
            title: format!("Migration risk: {:?}", risk_level),
            why: format!(
                "Estimated downtime {:.1}s, copy ~{:.0}s at 1Gbps for {:.1} GiB RAM",
                predicted_downtime, copy_sec, memory_gi
            ),
            confidence: 1.0 - risk_score.min(0.9),
            evidence: evidence.clone(),
            impact: "Brief connectivity pause possible during live migration".to_string(),
            rollback_safety: RollbackSafety::LowRisk,
            actions: vec![SuggestedAction {
                action_type: "migrate".to_string(),
                description: "Proceed with live migration during low-traffic window".to_string(),
                params: serde_json::json!({ "target_node": target_node }),
            }],
            label: IntelligenceLabel::Correlated,
        }];

        if matches!(risk_level, MigrationRiskLevel::High | MigrationRiskLevel::Critical) {
            recommendations.push(ExplainableRecommendation {
                title: "Defer migration".to_string(),
                why: "High risk signals detected".to_string(),
                confidence: 0.85,
                evidence: evidence.clone(),
                impact: "Avoid potential outage".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![],
                label: IntelligenceLabel::Heuristic,
            });
        }

        Ok(MigrationRiskAssessment {
            vm_id,
            risk_level,
            predicted_downtime_sec: predicted_downtime,
            bandwidth_required_bps: link_bps.min(bandwidth_bps * 8),
            rollback_confidence,
            recommendations,
            evidence,
        })
    }
}

fn parse_memory_gi(mem: &str) -> f64 {
    if let Some(gi) = mem.strip_suffix("Gi") {
        gi.parse().unwrap_or(4.0)
    } else if let Some(mi) = mem.strip_suffix("Mi") {
        mi.parse::<f64>().unwrap_or(4096.0) / 1024.0
    } else {
        4.0
    }
}
