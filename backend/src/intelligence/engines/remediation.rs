// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Autonomous remediation workflow engine.

use crate::db::DbPool;
use crate::error::Result;
use crate::intelligence::types::{
    ExplainableRecommendation, IntelligenceLabel, RollbackSafety, SuggestedAction,
};
use crate::services::auth_service::Claims;
use chrono::Utc;
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RemediationRun {
    pub id: String,
    pub vm_id: String,
    pub action: String,
    pub status: String,
    pub rollback_ref: Option<String>,
    pub created_at: chrono::DateTime<Utc>,
}

pub struct RemediationEngine;

impl RemediationEngine {
    pub async fn suggest(
        vm_id: &str,
        hypotheses: &[crate::intelligence::types::Hypothesis],
        policy: &str,
    ) -> Vec<ExplainableRecommendation> {
        let auto = policy == "auto_low_risk" || policy == "suggest";
        hypotheses
            .iter()
            .filter(|h| h.confidence >= 0.7)
            .map(|h| ExplainableRecommendation {
                title: format!("Remediation: {}", h.cause),
                why: format!(
                    "Confidence {:.0}% — policy: {}",
                    h.confidence * 100.0,
                    policy
                ),
                confidence: h.confidence,
                evidence: h.evidence.clone(),
                impact: if auto && policy == "auto_low_risk" {
                    "May execute automatically for low-risk actions".to_string()
                } else {
                    "Requires operator approval".to_string()
                },
                rollback_safety: RollbackSafety::MediumRisk,
                actions: vec![SuggestedAction {
                    action_type: "remediate".to_string(),
                    description: h.cause.clone(),
                    params: serde_json::json!({ "vm_id": vm_id }),
                }],
                label: IntelligenceLabel::Correlated,
            })
            .collect()
    }

    pub async fn record_run(
        db: &DbPool,
        vm_id: &str,
        action: &str,
        status: &str,
        rollback_ref: Option<&str>,
        detail: Option<serde_json::Value>,
    ) -> Result<RemediationRun> {
        let id = Uuid::new_v4().to_string();
        let detail_json = detail.map(|d| d.to_string());
        sqlx::query(
            "INSERT INTO remediation_runs (id, vm_id, action, status, rollback_ref, detail_json, created_at)
             VALUES (?, ?, ?, ?, ?, ?, datetime('now'))",
        )
        .bind(&id)
        .bind(vm_id)
        .bind(action)
        .bind(status)
        .bind(rollback_ref)
        .bind(detail_json)
        .execute(db)
        .await
        .map_err(|e| crate::error::AppError::Internal(format!("Record remediation: {}", e)))?;

        Ok(RemediationRun {
            id,
            vm_id: vm_id.to_string(),
            action: action.to_string(),
            status: status.to_string(),
            rollback_ref: rollback_ref.map(String::from),
            created_at: Utc::now(),
        })
    }

    pub fn policy_for_claims(claims: &Claims, setting: &str) -> String {
        match setting {
            "off" => "off".to_string(),
            "auto_low_risk" => {
                if claims.role.eq_ignore_ascii_case("admin")
                    || claims.role.eq_ignore_ascii_case("operator")
                {
                    "auto_low_risk".to_string()
                } else {
                    "suggest".to_string()
                }
            }
            _ => "suggest".to_string(),
        }
    }
}
