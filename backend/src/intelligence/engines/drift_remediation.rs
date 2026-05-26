// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! GitOps / config drift remediation planning.

use crate::error::Result;
use crate::intelligence::types::{
    DriftRemediationPlan, EvidenceRef, ExplainableRecommendation, IntelligenceLabel,
    RollbackSafety, SuggestedAction,
};
use crate::services::change_tracker::ChangeTracker;
use crate::services::cluster_manager::ClusterManager;
use std::sync::Arc;

pub struct DriftRemediationEngine;

impl DriftRemediationEngine {
    pub async fn plan(
        clusters: Arc<ClusterManager>,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<DriftRemediationPlan> {
        let vm_id = format!("{}/{}", namespace, vm_name);
        let tracker = ChangeTracker::new(clusters);
        let drift = tracker
            .get_drift_report(cluster_id, namespace, vm_name)
            .await?;

        let drift_count = drift.drifts.len();
        let impact = if drift_count == 0 {
            "No configuration drift detected".to_string()
        } else {
            format!(
                "{} field(s) differ from baseline — may cause reconcile failures or unexpected behavior",
                drift_count
            )
        };

        let steps: Vec<String> = if drift_count == 0 {
            vec!["No action required".to_string()]
        } else {
            vec![
                "Review drift report in VM Changes tab".to_string(),
                "Export current manifest and compare with GitOps source".to_string(),
                "Apply corrected manifest via GitOps PR or manual reconcile".to_string(),
                "Re-run drift detection to verify".to_string(),
            ]
        };

        let patch = if drift.drifts.is_empty() {
            None
        } else {
            Some(serde_json::json!({
                "op": "sync",
                "fields": drift.drifts.iter().map(|d| &d.field).collect::<Vec<_>>(),
            }))
        };

        let rollback_simulation = if drift_count > 0 {
            "Restoring baseline manifest would revert listed fields; verify workload state before apply"
                .to_string()
        } else {
            "No changes to simulate".to_string()
        };

        let recommendations = vec![ExplainableRecommendation {
            title: if drift_count > 0 {
                "Remediate configuration drift".to_string()
            } else {
                "Configuration in sync".to_string()
            },
            why: impact.clone(),
            confidence: if drift_count > 0 { 0.88 } else { 1.0 },
            evidence: vec![EvidenceRef {
                kind: "drift".to_string(),
                label: "Drift report".to_string(),
                detail: serde_json::to_value(&drift.drifts).unwrap_or_default(),
            }],
            impact: impact.clone(),
            rollback_safety: RollbackSafety::MediumRisk,
            actions: if drift_count > 0 {
                vec![SuggestedAction {
                    action_type: "gitops_pr".to_string(),
                    description: "Open GitOps PR with corrected manifest".to_string(),
                    params: serde_json::json!({ "vm_id": vm_id }),
                }]
            } else {
                vec![]
            },
            label: IntelligenceLabel::Correlated,
        }];

        Ok(DriftRemediationPlan {
            vm_id,
            impact,
            steps,
            patch,
            rollback_simulation,
            recommendations,
        })
    }
}
