// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Advisory capacity marketplace — ranks runtime pools by spare TEE/GPU capacity.

use chrono::Utc;
use kube::Client;

use crate::confidential::runtime_pool::{list_runtime_pools, RuntimePoolEntry};
use crate::error::Result;
use crate::intelligence::types::{
    CapacityMarketplace, CapacityOffer, EvidenceRef, ExplainableRecommendation, IntelligenceLabel,
    RollbackSafety, SuggestedAction,
};

pub struct CapacityMarketplaceEngine;

impl CapacityMarketplaceEngine {
    pub async fn marketplace(client: Option<Client>) -> Result<CapacityMarketplace> {
        let pools = list_runtime_pools(client).await;
        let mut offers: Vec<CapacityOffer> = pools
            .iter()
            .map(|p| Self::offer_from_pool(p))
            .filter(|o| o.ready_nodes > 0 || o.available_nodes > 0)
            .collect();
        offers.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let recommendations = Self::recommendations(&offers, &pools);
        Ok(CapacityMarketplace {
            offers,
            recommendations,
            timestamp: Utc::now(),
        })
    }

    fn offer_from_pool(entry: &RuntimePoolEntry) -> CapacityOffer {
        let spec = &entry.spec;
        let status = &entry.status;
        let spare = status
            .ready_nodes
            .saturating_sub(0)
            .max(0) as f64;
        let utilization = if status.node_count == 0 {
            1.0
        } else {
            1.0 - (status.ready_nodes as f64 / status.node_count as f64)
        };
        let mut score = spare * 10.0 + (1.0 - utilization) * 50.0;
        if status.phase == "Ready" {
            score += 20.0;
        }
        if spec.gpu {
            score += 5.0;
        }
        let tier = spec
            .security_profiles
            .first()
            .cloned()
            .unwrap_or_else(|| "standard-confidential".into());
        CapacityOffer {
            pool_name: spec.name.clone(),
            display_name: spec.display_name.clone(),
            tee: spec.tee.clone(),
            runtime_class: spec.runtime_class.clone(),
            available_nodes: status.node_count,
            ready_nodes: status.ready_nodes,
            gpu: spec.gpu,
            region: spec.region.clone(),
            tier,
            phase: status.phase.clone(),
            score,
        }
    }

    fn recommendations(
        offers: &[CapacityOffer],
        pools: &[RuntimePoolEntry],
    ) -> Vec<ExplainableRecommendation> {
        let mut out = Vec::new();
        if let Some(best) = offers.first() {
            out.push(ExplainableRecommendation {
                title: format!("Prefer pool {}", best.display_name),
                why: format!(
                    "Highest availability score ({:.0}) with {}/{} ready nodes",
                    best.score, best.ready_nodes, best.available_nodes
                ),
                confidence: 0.78,
                evidence: vec![EvidenceRef {
                    kind: "runtime_pool".to_string(),
                    label: best.pool_name.clone(),
                    detail: serde_json::json!({
                        "tee": best.tee,
                        "gpu": best.gpu,
                        "phase": best.phase,
                    }),
                }],
                impact: "Improves placement success for confidential workloads".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![SuggestedAction {
                    action_type: "select_pool".to_string(),
                    description: format!("Use runtime pool {}", best.pool_name),
                    params: serde_json::json!({ "runtimePoolRef": best.pool_name }),
                }],
                label: IntelligenceLabel::Heuristic,
            });
        }
        let degraded: Vec<_> = pools
            .iter()
            .filter(|p| p.status.phase == "NoCapacity" || p.status.phase == "Degraded")
            .collect();
        for p in degraded {
            out.push(ExplainableRecommendation {
                title: format!("Pool {} needs capacity", p.spec.display_name),
                why: format!(
                    "Phase {} — only {}/{} nodes ready",
                    p.status.phase, p.status.ready_nodes, p.status.node_count
                ),
                confidence: 0.85,
                evidence: vec![EvidenceRef {
                    kind: "runtime_pool".to_string(),
                    label: p.spec.name.clone(),
                    detail: serde_json::json!({ "phase": p.status.phase }),
                }],
                impact: "Workloads targeting this pool may fail scheduler admission".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![SuggestedAction {
                    action_type: "scale_pool".to_string(),
                    description: "Add TEE-capable nodes matching pool nodeSelector".to_string(),
                    params: serde_json::json!({ "pool": p.spec.name }),
                }],
                label: IntelligenceLabel::Correlated,
            });
        }
        out
    }
}
