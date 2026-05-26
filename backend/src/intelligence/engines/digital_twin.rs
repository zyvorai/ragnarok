// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! VM performance digital twin (what-if simulation).

use crate::error::Result;
use crate::intelligence::types::{
    EvidenceRef, ExplainableRecommendation, IntelligenceLabel, RollbackSafety, SuggestedAction,
    TwinSimulationRequest, TwinSimulationResult,
};
use crate::services::metrics_service::MetricsService;

pub struct DigitalTwinEngine;

impl DigitalTwinEngine {
    pub async fn simulate(
        metrics: &MetricsService,
        req: &TwinSimulationRequest,
    ) -> Result<TwinSimulationResult> {
        let vm_name = req
            .vm_id
            .split('/')
            .next_back()
            .unwrap_or(&req.vm_id);

        let current = metrics.get_vm_metrics(vm_name).await.ok();
        let cpu_usage = current.as_ref().map(|m| m.cpu_usage_percent).unwrap_or(50.0);
        let mem_pct = current
            .as_ref()
            .map(|m| {
                if m.memory_total_bytes > 0 {
                    (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
                } else {
                    50.0
                }
            })
            .unwrap_or(50.0);

        let proposed_cpu = req.cpu_cores.unwrap_or(4) as f64;
        let proposed_mem_gi = req.memory_gi.unwrap_or(8.0);

        let cpu_throttle_risk = if cpu_usage > proposed_cpu * 20.0 {
            0.85
        } else if cpu_usage > proposed_cpu * 15.0 {
            0.5
        } else {
            0.15
        };

        let memory_pressure_risk = if mem_pct > 90.0 && proposed_mem_gi < 8.0 {
            0.9
        } else if mem_pct > 75.0 {
            0.4
        } else {
            0.1
        };

        let migration_copy = req.target_node.as_ref().map(|_| proposed_mem_gi * 0.8);

        let mut recommendations = Vec::new();
        if cpu_throttle_risk > 0.6 {
            recommendations.push(ExplainableRecommendation {
                title: "High CPU throttle risk".to_string(),
                why: format!(
                    "Current usage {:.0}% may exceed proposed {} cores",
                    cpu_usage, proposed_cpu
                ),
                confidence: cpu_throttle_risk,
                evidence: vec![EvidenceRef {
                    kind: "simulation".to_string(),
                    label: "CPU model".to_string(),
                    detail: serde_json::json!({ "cpu_usage_percent": cpu_usage }),
                }],
                impact: "Workload may be throttled after change".to_string(),
                rollback_safety: RollbackSafety::LowRisk,
                actions: vec![SuggestedAction {
                    action_type: "resize".to_string(),
                    description: "Increase CPU allocation".to_string(),
                    params: serde_json::json!({ "cpu": proposed_cpu + 2.0 }),
                }],
                label: IntelligenceLabel::Heuristic,
            });
        }

        Ok(TwinSimulationResult {
            vm_id: req.vm_id.clone(),
            cpu_throttle_risk,
            memory_pressure_risk,
            migration_copy_time_sec: migration_copy,
            recommendations,
            feature_status: "stable".to_string(),
        })
    }
}
