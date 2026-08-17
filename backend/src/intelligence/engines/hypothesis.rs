// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Rank hypotheses from collector signals.

use crate::intelligence::types::{
    ExplainableRecommendation, Hypothesis, RawSignal, RollbackSafety, SuggestedAction,
};

pub struct HypothesisEngine;

impl HypothesisEngine {
    pub fn rank_signals(signals: Vec<RawSignal>, top_n: usize) -> Vec<Hypothesis> {
        let mut sorted = signals;
        sorted.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        sorted
            .into_iter()
            .take(top_n)
            .enumerate()
            .map(|(i, s)| Hypothesis {
                rank: (i + 1) as u32,
                cause: s.cause,
                confidence: s.confidence,
                evidence: s.evidence,
            })
            .collect()
    }

    pub fn hypotheses_to_recommendations(
        hypotheses: &[Hypothesis],
    ) -> Vec<ExplainableRecommendation> {
        hypotheses
            .iter()
            .map(|h| {
                let action = suggest_action_for_cause(&h.cause);
                ExplainableRecommendation {
                    title: format!("Address: {}", h.cause),
                    why: format!(
                        "Ranked hypothesis #{} with {:.0}% confidence",
                        h.rank,
                        h.confidence * 100.0
                    ),
                    confidence: h.confidence,
                    evidence: h.evidence.clone(),
                    impact: "May resolve observed symptoms".to_string(),
                    rollback_safety: action.rollback,
                    actions: vec![action.action],
                    label: crate::intelligence::types::IntelligenceLabel::Correlated,
                }
            })
            .collect()
    }
}

struct ActionPair {
    action: SuggestedAction,
    rollback: RollbackSafety,
}

fn suggest_action_for_cause(cause: &str) -> ActionPair {
    let lower = cause.to_lowercase();
    if lower.contains("node") || lower.contains("pressure") {
        ActionPair {
            action: SuggestedAction {
                action_type: "migrate".to_string(),
                description: "Live migrate VM to a less loaded node".to_string(),
                params: serde_json::json!({}),
            },
            rollback: RollbackSafety::LowRisk,
        }
    } else if lower.contains("pvc") || lower.contains("storage") {
        ActionPair {
            action: SuggestedAction {
                action_type: "storage_check".to_string(),
                description: "Verify PVC binding and storage class health".to_string(),
                params: serde_json::json!({}),
            },
            rollback: RollbackSafety::Safe,
        }
    } else if lower.contains("cpu") || lower.contains("throttl") {
        ActionPair {
            action: SuggestedAction {
                action_type: "resize".to_string(),
                description: "Increase CPU limits or cores".to_string(),
                params: serde_json::json!({ "resource": "cpu" }),
            },
            rollback: RollbackSafety::LowRisk,
        }
    } else if lower.contains("memory") || lower.contains("oom") {
        ActionPair {
            action: SuggestedAction {
                action_type: "resize".to_string(),
                description: "Increase memory allocation".to_string(),
                params: serde_json::json!({ "resource": "memory" }),
            },
            rollback: RollbackSafety::LowRisk,
        }
    } else if lower.contains("network") {
        ActionPair {
            action: SuggestedAction {
                action_type: "network_debug".to_string(),
                description: "Run network diagnostics on VM interfaces".to_string(),
                params: serde_json::json!({}),
            },
            rollback: RollbackSafety::Safe,
        }
    } else {
        ActionPair {
            action: SuggestedAction {
                action_type: "investigate".to_string(),
                description: "Review events and metrics for this workload".to_string(),
                params: serde_json::json!({}),
            },
            rollback: RollbackSafety::Safe,
        }
    }
}
