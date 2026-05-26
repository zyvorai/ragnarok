//! Intelligent placement scoring for VMs.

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
        let client = clusters.get_client(cluster_id).await?;
        let node_api: Api<Node> = Api::all(client);
        let nodes = node_api.list(&ListParams::default()).await.map_err(|e| {
            crate::error::AppError::Internal(format!("List nodes: {}", e))
        })?;

        let candidate_set: Option<std::collections::HashSet<String>> =
            candidates.map(|c| c.into_iter().collect());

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
        let recommendations = vec![ExplainableRecommendation {
            title: "Placement suggestion".to_string(),
            why: top
                .as_ref()
                .map(|n| format!("Best candidate node: {}", n))
                .unwrap_or_else(|| "No suitable nodes found".to_string()),
            confidence: scores.first().map(|s| s.score / 100.0).unwrap_or(0.0),
            evidence: vec![EvidenceRef {
                kind: "placement".to_string(),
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
            label: IntelligenceLabel::Heuristic,
        }];

        Ok(PlacementResult {
            vm_id: vm_id.to_string(),
            candidates: scores,
            recommendations,
        })
    }
}
