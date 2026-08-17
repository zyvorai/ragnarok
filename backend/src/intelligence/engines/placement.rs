// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Intelligent placement scoring for VMs.

use crate::confidential::attestation::AttestationService;
use crate::confidential::cluster_tee::{node_has_label_true, LABEL_SEV, LABEL_SNP, LABEL_TDX};
use crate::confidential::models::{ConfidentialTee, ConfidentialVmSpec};
use crate::confidential::network::compute_trust_score;
use crate::error::Result;
use crate::intelligence::types::{
    EvidenceRef, ExplainableRecommendation, IntelligenceLabel, PlacementResult, PlacementScore,
    RollbackSafety, SuggestedAction,
};
use crate::services::cluster_manager::ClusterManager;
use k8s_openapi::api::core::v1::Node;
use kube::api::ListParams;
use kube::Api;
use std::sync::Arc;

pub struct PlacementEngine;

impl PlacementEngine {
    pub async fn score_nodes(
        clusters: Arc<ClusterManager>,
        cluster_id: Option<&str>,
        vm_id: &str,
        candidates: Option<Vec<String>>,
    ) -> Result<PlacementResult> {
        Self::score_nodes_inner(clusters, cluster_id, vm_id, candidates, None).await
    }

    pub async fn score_nodes_confidential(
        clusters: Arc<ClusterManager>,
        cluster_id: Option<&str>,
        vm_id: &str,
        candidates: Option<Vec<String>>,
        confidential: Option<&ConfidentialVmSpec>,
    ) -> Result<PlacementResult> {
        Self::score_nodes_inner(clusters, cluster_id, vm_id, candidates, confidential).await
    }

    async fn score_nodes_inner(
        clusters: Arc<ClusterManager>,
        cluster_id: Option<&str>,
        vm_id: &str,
        candidates: Option<Vec<String>>,
        confidential: Option<&ConfidentialVmSpec>,
    ) -> Result<PlacementResult> {
        let client = clusters.get_client(cluster_id).await?;
        let node_api: Api<Node> = Api::all(client);
        let nodes = node_api
            .list(&ListParams::default())
            .await
            .map_err(|e| crate::error::AppError::Internal(format!("List nodes: {}", e)))?;

        let candidate_set: Option<std::collections::HashSet<String>> =
            candidates.map(|c| c.into_iter().collect());

        let att_svc = AttestationService::new(crate::confidential::data_dir());
        let trust_aware = confidential.map(|c| c.enabled).unwrap_or(false);

        let mut scores = Vec::new();
        for node in &nodes.items {
            let name = match node.metadata.name.as_ref() {
                Some(n) => n.clone(),
                None => continue,
            };
            if let Some(ref set) = candidate_set {
                if !set.contains(&name) {
                    continue;
                }
            }

            let mut score = 100.0_f64;
            let mut reasons = Vec::new();

            if let Some(cond) = node.status.as_ref().and_then(|s| s.conditions.as_ref()) {
                for c in cond {
                    if c.type_ == "Ready" && c.status != "True" {
                        score -= 50.0;
                        reasons.push("Node not Ready".to_string());
                    }
                    if c.type_ == "MemoryPressure" && c.status == "True" {
                        score -= 20.0;
                        reasons.push("Memory pressure".to_string());
                    }
                    if c.type_ == "DiskPressure" && c.status == "True" {
                        score -= 15.0;
                        reasons.push("Disk pressure".to_string());
                    }
                }
            }

            if let Some(alloc) = node.status.as_ref().and_then(|s| s.allocatable.as_ref()) {
                if let Some(cpu) = alloc.get("cpu") {
                    let cores: f64 = cpu.0.parse().unwrap_or(0.0);
                    if cores < 4.0 {
                        score -= 10.0;
                        reasons.push(format!("Low allocatable CPU ({})", cpu.0));
                    }
                }
            }

            if let Some(conf) = confidential {
                if conf.enabled {
                    let labels = node.metadata.labels.as_ref();
                    let snp = node_has_label_true(labels, LABEL_SNP)
                        || node_has_label_true(labels, "kubevirt.io/sev-snp");
                    let tdx = node_has_label_true(labels, LABEL_TDX);
                    let sev = node_has_label_true(labels, LABEL_SEV);

                    match conf.tee {
                        ConfidentialTee::Tdx if !tdx => {
                            score = 0.0;
                            reasons.push("Node lacks TDX".to_string());
                        }
                        ConfidentialTee::SevSnp if !snp => {
                            score = 0.0;
                            reasons.push("Node lacks SEV-SNP".to_string());
                        }
                        ConfidentialTee::Sev | ConfidentialTee::SevEs if !sev && !snp => {
                            score = 0.0;
                            reasons.push("Node lacks SEV".to_string());
                        }
                        _ => {}
                    }

                    if conf.isolation.debug_allowed {
                        score -= 15.0;
                        reasons.push("Debug allowed — firmware exposure".to_string());
                    }

                    if conf.attestation.required && !att_svc.passed(vm_id) {
                        score -= 10.0;
                        reasons.push("Attestation not yet passed for VM".to_string());
                    }

                    let trust = compute_trust_score(
                        vm_id,
                        att_svc.passed(vm_id),
                        1,
                        conf.isolation.debug_allowed,
                        conf.image_digest.as_deref(),
                    );
                    if trust.composite < 0.5 {
                        score -= 20.0;
                        reasons.push(format!(
                            "Low composite trust ({:.0}%)",
                            trust.composite * 100.0
                        ));
                    }
                }
            }

            if score > 0.0 {
                scores.push(PlacementScore {
                    node_name: name,
                    score: score.max(0.0),
                    reasons,
                });
            }
        }

        scores.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let top = scores.first().map(|s| s.node_name.clone());
        let label = if trust_aware {
            IntelligenceLabel::Correlated
        } else {
            IntelligenceLabel::Heuristic
        };
        let recommendations = vec![ExplainableRecommendation {
            title: if trust_aware {
                "Confidential placement suggestion".to_string()
            } else {
                "Placement suggestion".to_string()
            },
            why: top
                .as_ref()
                .map(|n| format!("Best candidate node: {}", n))
                .unwrap_or_else(|| {
                    if trust_aware {
                        "No nodes meet confidential TEE / trust requirements".to_string()
                    } else {
                        "No suitable nodes found".to_string()
                    }
                }),
            confidence: scores.first().map(|s| s.score / 100.0).unwrap_or(0.0),
            evidence: vec![EvidenceRef {
                kind: if trust_aware {
                    "confidential_placement".to_string()
                } else {
                    "placement".to_string()
                },
                label: "Node scores".to_string(),
                detail: serde_json::json!(scores),
            }],
            impact: "Advisory only — does not modify scheduling".to_string(),
            rollback_safety: RollbackSafety::Safe,
            actions: top
                .map(|n| {
                    vec![SuggestedAction {
                        action_type: "migrate".to_string(),
                        description: format!("Consider placing workload on {}", n),
                        params: serde_json::json!({ "node": n }),
                    }]
                })
                .unwrap_or_default(),
            label,
        }];

        Ok(PlacementResult {
            vm_id: vm_id.to_string(),
            candidates: scores,
            recommendations,
        })
    }
}
