// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Self-tuning infrastructure — advisory cluster tuning signals (no auto-apply by default).

use chrono::Utc;
use kube::Client;

use crate::confidential::fabric_probes;
use crate::confidential::runtime_pool::list_runtime_pools;
use crate::confidential::spire;
use crate::error::Result;
use crate::intelligence::types::{
    EvidenceRef, ExplainableRecommendation, IntelligenceLabel, RollbackSafety, SelfTuningSignal,
    SelfTuningStatus, SuggestedAction,
};
use crate::services::metrics_service::MetricsService;

pub struct SelfTuningEngine;

impl SelfTuningEngine {
    pub fn autonomy_mode() -> String {
        std::env::var("RAGNAROK_AUTONOMY_POLICY").unwrap_or_else(|_| "suggest".into())
    }

    pub async fn status(
        metrics: &MetricsService,
        client: Option<Client>,
    ) -> Result<SelfTuningStatus> {
        let mode = Self::autonomy_mode();
        let mut signals = Vec::new();
        let mut recommendations = Vec::new();

        if let Ok(forecast) = metrics.get_capacity_forecast("").await {
            if forecast.cpu_usage_percent > 80.0 {
                signals.push(SelfTuningSignal {
                    id: "cpu_pressure".into(),
                    severity: "high".into(),
                    summary: format!("Cluster CPU at {:.0}%", forecast.cpu_usage_percent),
                    source: "metrics".into(),
                });
                recommendations.push(Self::rec(
                    "Review VM density on hot nodes",
                    "CPU utilization exceeds 80% — consider live migration or new nodes",
                    0.82,
                    "cpu_pressure",
                ));
            }
            if forecast.memory_usage_percent > 80.0 {
                signals.push(SelfTuningSignal {
                    id: "memory_pressure".into(),
                    severity: "high".into(),
                    summary: format!("Cluster memory at {:.0}%", forecast.memory_usage_percent),
                    source: "metrics".into(),
                });
            }
        }

        let pools = list_runtime_pools(client.clone()).await;
        let no_cap = pools
            .iter()
            .filter(|p| p.status.phase == "NoCapacity")
            .count();
        if no_cap > 0 {
            signals.push(SelfTuningSignal {
                id: "pool_no_capacity".into(),
                severity: "medium".into(),
                summary: format!("{no_cap} runtime pool(s) report NoCapacity"),
                source: "runtime_pools".into(),
            });
            recommendations.push(Self::rec(
                "Expand confidential runtime pools",
                "Label and join TEE nodes to pools in NoCapacity phase",
                0.88,
                "pool_no_capacity",
            ));
        }

        let spire = spire::status();
        if spire.enabled && !spire.agent_reachable {
            signals.push(SelfTuningSignal {
                id: "spire_degraded".into(),
                severity: "medium".into(),
                summary: "SPIRE enabled but agent socket unreachable".into(),
                source: "spire".into(),
            });
            recommendations.push(Self::rec(
                "Restore SPIRE agent connectivity",
                "Mount SPIRE agent socket or reinstall deploy/confidential/spire/",
                0.9,
                "spire_degraded",
            ));
        }

        if let Some(ref c) = client {
            let probes = fabric_probes::probe_cluster(Some(c)).await;
            if probes.coco.status != "ready" {
                signals.push(SelfTuningSignal {
                    id: "coco_not_ready".into(),
                    severity: "low".into(),
                    summary: format!("CoCo fabric status: {}", probes.coco.status),
                    source: "fabric_probes".into(),
                });
            }
        }

        if recommendations.is_empty() {
            recommendations.push(ExplainableRecommendation {
                title: "Cluster tuning posture healthy".to_string(),
                why: "No high-severity self-tuning signals detected".to_string(),
                confidence: 0.7,
                evidence: vec![],
                impact: "No action required".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![],
                label: IntelligenceLabel::Heuristic,
            });
        }

        Ok(SelfTuningStatus {
            mode,
            active_signals: signals,
            recommendations,
            timestamp: Utc::now(),
        })
    }

    fn rec(title: &str, why: &str, confidence: f64, signal_id: &str) -> ExplainableRecommendation {
        ExplainableRecommendation {
            title: title.to_string(),
            why: why.to_string(),
            confidence,
            evidence: vec![EvidenceRef {
                kind: "self_tuning".to_string(),
                label: signal_id.to_string(),
                detail: serde_json::json!({}),
            }],
            impact: "Advisory — operator approval required unless auto_low_risk".to_string(),
            rollback_safety: RollbackSafety::LowRisk,
            actions: vec![SuggestedAction {
                action_type: "review".to_string(),
                description: title.to_string(),
                params: serde_json::json!({ "signal": signal_id }),
            }],
            label: IntelligenceLabel::Correlated,
        }
    }
}
