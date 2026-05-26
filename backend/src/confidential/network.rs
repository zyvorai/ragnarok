// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Zero-trust networking — Cilium + PacketWolf attestation-bound identity.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrustRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTrustScore {
    pub workload: String,
    pub attestation_score: f64,
    pub network_policy_score: f64,
    pub firmware_exposure_score: f64,
    pub composite: f64,
    pub risk_level: TrustRiskLevel,
    pub risk_summary: String,
    pub spiffe_id: Option<String>,
}

pub fn compute_trust_score(
    workload: &str,
    attestation_passed: bool,
    cilium_policy_count: u32,
    debug_allowed: bool,
    launch_digest: Option<&str>,
) -> NetworkTrustScore {
    let attestation_score: f64 = if attestation_passed { 1.0 } else { 0.0 };
    let network_policy_score: f64 = if cilium_policy_count > 0 {
        0.9
    } else {
        0.5
    };
    let firmware_exposure_score: f64 = if debug_allowed { 0.3 } else { 0.95 };

    // Side-channel exposure heuristic (Phase 3 preview — research-backed weights TBD)
    let side_channel_score: f64 = if debug_allowed {
        0.4
    } else if launch_digest.is_some() {
        0.85
    } else {
        0.65
    };

    let composite: f64 = attestation_score * 0.45_f64
        + network_policy_score * 0.25_f64
        + firmware_exposure_score * 0.15_f64
        + side_channel_score * 0.15_f64;
    let composite = composite.clamp(0.0_f64, 1.0_f64);

    let spiffe_id = Some(super::spire::workload_spiffe_id(workload, launch_digest));
    let (risk_level, risk_summary) = classify_risk(composite, attestation_passed, debug_allowed);

    NetworkTrustScore {
        workload: workload.to_string(),
        attestation_score,
        network_policy_score,
        firmware_exposure_score,
        composite,
        risk_level,
        risk_summary,
        spiffe_id,
    }
}

pub fn classify_risk(
    composite: f64,
    attestation_passed: bool,
    debug_allowed: bool,
) -> (TrustRiskLevel, String) {
    if !attestation_passed {
        return (
            TrustRiskLevel::Critical,
            "Attestation not passed — secrets and east-west trust should be blocked".into(),
        );
    }
    if debug_allowed {
        return (
            TrustRiskLevel::High,
            "Debug allowed — reduced firmware assurance".into(),
        );
    }
    if composite >= 0.85 {
        (
            TrustRiskLevel::Low,
            "Measured boot and policy posture look healthy".into(),
        )
    } else if composite >= 0.65 {
        (
            TrustRiskLevel::Medium,
            "Some trust signals are weak — review network policy and image digest".into(),
        )
    } else {
        (
            TrustRiskLevel::High,
            "Composite trust score below enterprise threshold".into(),
        )
    }
}

pub fn packetwolf_policy_hints() -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert(
        "packetwolf.zyvor.dev/verify-east-west".into(),
        "true".into(),
    );
    m.insert(
        "packetwolf.zyvor.dev/alert-crypto-miner".into(),
        "true".into(),
    );
    m
}
