// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! AI trust evaluation — quarantine/revoke signals with side-channel scoring.

use super::attestation::AttestationService;
use super::models::ConfidentialVmSpec;
use super::network::compute_trust_score;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustEvaluateRequest {
    pub vm_id: String,
    #[serde(default)]
    pub confidential: Option<ConfidentialVmSpec>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrustAction {
    Allow,
    AdvisoryQuarantine,
    AdvisoryRevoke,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustEvaluateResult {
    pub vm_id: String,
    pub composite: f64,
    pub side_channel_score: f64,
    pub action: TrustAction,
    pub summary: String,
    pub spiffe_id: Option<String>,
    pub label: String,
    pub evidence: Vec<String>,
}

pub fn evaluate_trust(req: &TrustEvaluateRequest) -> TrustEvaluateResult {
    let conf = req.confidential.as_ref().cloned().unwrap_or_default();
    let att = AttestationService::new(crate::confidential::data_dir());
    let passed = att.passed(&req.vm_id);

    let trust = compute_trust_score(
        &req.vm_id,
        passed,
        if conf.enabled { 1 } else { 0 },
        conf.isolation.debug_allowed,
        conf.image_digest.as_deref(),
    );

    let (action, summary, evidence) = if !conf.enabled {
        (
            TrustAction::Allow,
            "Workload is not confidential — no trust gate applied".into(),
            vec![],
        )
    } else if !passed && conf.attestation.required {
        (
            TrustAction::AdvisoryRevoke,
            "Attestation required but not passed — quarantine secrets and block east-west".into(),
            vec![
                "attestation: fail".into(),
                "secrets: attest-gated hold".into(),
            ],
        )
    } else if trust.composite < 0.5 {
        (
            TrustAction::AdvisoryQuarantine,
            format!(
                "Composite trust {:.0}% — flag for operator review",
                trust.composite * 100.0
            ),
            vec![format!("composite: {:.2}", trust.composite)],
        )
    } else if conf.isolation.debug_allowed || trust.side_channel_score < 0.5 {
        (
            TrustAction::AdvisoryQuarantine,
            format!(
                "Side-channel exposure elevated ({:.0}%) — {}",
                trust.side_channel_score * 100.0,
                trust.side_channel_summary
            ),
            vec![
                format!("side_channel: {:.2}", trust.side_channel_score),
                trust.side_channel_summary.clone(),
            ],
        )
    } else {
        (
            TrustAction::Allow,
            format!(
                "Trust composite {:.0}% — no advisory action",
                trust.composite * 100.0
            ),
            vec![],
        )
    };

    TrustEvaluateResult {
        vm_id: req.vm_id.clone(),
        composite: trust.composite,
        side_channel_score: trust.side_channel_score,
        action,
        summary,
        spiffe_id: trust.spiffe_id,
        label: "production".into(),
        evidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_confidential_allows() {
        let r = evaluate_trust(&TrustEvaluateRequest {
            vm_id: "vm-a".into(),
            confidential: None,
        });
        assert_eq!(r.action, TrustAction::Allow);
    }
}
