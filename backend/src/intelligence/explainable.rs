// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Convert legacy AI outputs to ExplainableRecommendation.

use crate::ai::{
    anomaly_detector::Anomaly, cost_optimizer::CostRecommendation,
    resource_optimizer::ResourceRecommendation,
};
use crate::intelligence::types::{
    EvidenceRef, ExplainableRecommendation, IntelligenceLabel, RollbackSafety, SuggestedAction,
};

pub fn from_resource_recommendation(r: &ResourceRecommendation) -> ExplainableRecommendation {
    ExplainableRecommendation {
        title: format!("Right-size {} resources", r.vm_name),
        why: r.reasoning.clone(),
        confidence: r.confidence,
        evidence: vec![EvidenceRef {
            kind: "metrics".to_string(),
            label: "Resource usage".to_string(),
            detail: serde_json::json!({
                "current_cpu": r.current_cpu,
                "current_memory": r.current_memory,
                "recommended_cpu": r.recommended_cpu,
                "recommended_memory": r.recommended_memory,
            }),
        }],
        impact: r.performance_impact.clone(),
        rollback_safety: RollbackSafety::LowRisk,
        actions: vec![SuggestedAction {
            action_type: "resize".to_string(),
            description: format!(
                "Resize to {} CPU / {}",
                r.recommended_cpu, r.recommended_memory
            ),
            params: serde_json::json!({
                "cpu": r.recommended_cpu,
                "memory": r.recommended_memory,
            }),
        }],
        label: IntelligenceLabel::Heuristic,
    }
}

pub fn from_cost_recommendation(r: &CostRecommendation) -> ExplainableRecommendation {
    ExplainableRecommendation {
        title: r.action.clone(),
        why: format!("Estimated savings: ${:.2}", r.impact),
        confidence: 0.75,
        evidence: vec![EvidenceRef {
            kind: "cost".to_string(),
            label: "Cost analysis".to_string(),
            detail: serde_json::json!({ "effort": r.effort, "priority": r.priority }),
        }],
        impact: format!("${:.2}/month potential savings", r.impact),
        rollback_safety: RollbackSafety::Safe,
        actions: vec![SuggestedAction {
            action_type: "cost_optimize".to_string(),
            description: r.action.clone(),
            params: serde_json::json!({}),
        }],
        label: IntelligenceLabel::Heuristic,
    }
}

pub fn from_anomaly(a: &Anomaly) -> ExplainableRecommendation {
    ExplainableRecommendation {
        title: format!("{:?} detected", a.anomaly_type),
        why: a.description.clone(),
        confidence: a.confidence,
        evidence: vec![EvidenceRef {
            kind: "metrics".to_string(),
            label: "Anomaly metrics".to_string(),
            detail: serde_json::json!({
                "current": a.metrics.current_value,
                "expected": a.metrics.expected_value,
                "deviation_pct": a.metrics.deviation_percentage,
            }),
        }],
        impact: a.recommended_action.clone(),
        rollback_safety: RollbackSafety::Safe,
        actions: vec![SuggestedAction {
            action_type: "investigate".to_string(),
            description: a.recommended_action.clone(),
            params: serde_json::json!({ "vm_name": a.vm_name }),
        }],
        label: IntelligenceLabel::Heuristic,
    }
}

pub fn from_healing_action(
    vm_name: &str,
    issue: &str,
    action: &str,
    success: bool,
    confidence: f64,
) -> ExplainableRecommendation {
    ExplainableRecommendation {
        title: if success {
            format!("Healed: {}", issue)
        } else {
            format!("Healing failed: {}", issue)
        },
        why: action.to_string(),
        confidence,
        evidence: vec![EvidenceRef {
            kind: "remediation".to_string(),
            label: vm_name.to_string(),
            detail: serde_json::json!({ "success": success }),
        }],
        impact: if success {
            "Issue may be resolved".to_string()
        } else {
            "Manual intervention required".to_string()
        },
        rollback_safety: if success {
            RollbackSafety::MediumRisk
        } else {
            RollbackSafety::Safe
        },
        actions: vec![],
        label: IntelligenceLabel::Heuristic,
    }
}
