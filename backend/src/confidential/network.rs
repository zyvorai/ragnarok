// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Zero-trust networking — Cilium + PacketWolf attestation-bound identity.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::side_channel::{self, SideChannelFactors};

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
    pub side_channel_score: f64,
    pub composite: f64,
    pub risk_level: TrustRiskLevel,
    pub risk_summary: String,
    pub side_channel_summary: String,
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
    let network_policy_score: f64 = if cilium_policy_count > 0 { 0.9 } else { 0.5 };
    let firmware_exposure_score: f64 = if debug_allowed { 0.3 } else { 0.95 };

    let sc_factors =
        SideChannelFactors::from_workload(debug_allowed, launch_digest, cilium_policy_count);
    let side_channel_score = side_channel::compute_side_channel_score(&sc_factors);
    let side_channel_summary = side_channel::risk_summary(&sc_factors, side_channel_score);

    let composite: f64 = attestation_score * 0.40_f64
        + network_policy_score * 0.22_f64
        + firmware_exposure_score * 0.13_f64
        + side_channel_score * 0.25_f64;
    let composite = composite.clamp(0.0_f64, 1.0_f64);

    let spiffe_id = Some(super::spire::workload_spiffe_id(workload, launch_digest));
    let (risk_level, risk_summary) = classify_risk(
        composite,
        attestation_passed,
        debug_allowed,
        side_channel_score,
    );

    NetworkTrustScore {
        workload: workload.to_string(),
        attestation_score,
        network_policy_score,
        firmware_exposure_score,
        side_channel_score,
        composite,
        risk_level,
        risk_summary,
        side_channel_summary,
        spiffe_id,
    }
}

pub fn classify_risk(
    composite: f64,
    attestation_passed: bool,
    debug_allowed: bool,
    side_channel_score: f64,
) -> (TrustRiskLevel, String) {
    if !attestation_passed {
        return (
            TrustRiskLevel::Critical,
            "Attestation not passed — secrets and east-west trust should be blocked".into(),
        );
    }
    if debug_allowed || side_channel_score < 0.5 {
        return (
            TrustRiskLevel::High,
            "Debug or side-channel exposure elevated — review firmware and host isolation".into(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_attestation_is_always_critical() {
        let (level, _) = classify_risk(0.99, false, false, 1.0);
        assert_eq!(level, TrustRiskLevel::Critical);
    }

    #[test]
    fn debug_or_low_side_channel_is_high_even_with_good_composite() {
        let (level, _) = classify_risk(0.95, true, true, 1.0);
        assert_eq!(level, TrustRiskLevel::High);

        let (level, _) = classify_risk(0.95, true, false, 0.2);
        assert_eq!(level, TrustRiskLevel::High);
    }

    #[test]
    fn composite_thresholds_map_to_risk_levels() {
        let (level, _) = classify_risk(0.9, true, false, 0.9);
        assert_eq!(level, TrustRiskLevel::Low);

        let (level, _) = classify_risk(0.7, true, false, 0.9);
        assert_eq!(level, TrustRiskLevel::Medium);

        let (level, _) = classify_risk(0.5, true, false, 0.9);
        assert_eq!(level, TrustRiskLevel::High);
    }

    #[test]
    fn compute_trust_score_rewards_attestation_and_policy() {
        let good = compute_trust_score("vm-good", true, 2, false, Some("digest-1"));
        let bad = compute_trust_score("vm-bad", false, 0, true, None);

        assert!(good.composite > bad.composite);
        assert_eq!(good.risk_level, TrustRiskLevel::Low);
        assert_eq!(bad.risk_level, TrustRiskLevel::Critical);
        assert!(good.spiffe_id.is_some());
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
