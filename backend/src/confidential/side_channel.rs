// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Side-channel exposure scoring for confidential workloads.
//!
//! Weights align with CCC / AMD SEV-SNP guidance: debug interfaces, SMT, measured
//! boot, network isolation, and co-tenancy materially affect cache/timing risk.

use serde::{Deserialize, Serialize};

/// Inputs used to derive side-channel exposure (0.0 = high risk, 1.0 = low risk).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SideChannelFactors {
    pub debug_allowed: bool,
    /// Simultaneous multithreading / hyperthreading on the host.
    pub smt_enabled: bool,
    pub measured_boot: bool,
    /// Cilium or other east-west policy present for the workload namespace.
    pub network_isolated: bool,
    /// Workload shares a node pool with unrelated tenants.
    pub shared_tenant: bool,
}

impl SideChannelFactors {
    pub fn from_workload(
        debug_allowed: bool,
        launch_digest: Option<&str>,
        cilium_policy_count: u32,
    ) -> Self {
        Self {
            debug_allowed,
            smt_enabled: std::env::var("RAGNAROK_SMT_ENABLED")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
            measured_boot: launch_digest.is_some(),
            network_isolated: cilium_policy_count > 0,
            shared_tenant: std::env::var("RAGNAROK_SHARED_TENANCY")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        }
    }
}

/// Composite side-channel score in [0.0, 1.0] (higher = lower exposure).
pub fn compute_side_channel_score(factors: &SideChannelFactors) -> f64 {
    let mut score = 1.0_f64;
    if factors.debug_allowed {
        score -= 0.35;
    }
    if factors.smt_enabled {
        score -= 0.15;
    }
    if !factors.measured_boot {
        score -= 0.20;
    }
    if !factors.network_isolated {
        score -= 0.15;
    }
    if factors.shared_tenant {
        score -= 0.10;
    }
    score.clamp(0.0, 1.0)
}

pub fn risk_summary(factors: &SideChannelFactors, score: f64) -> String {
    if factors.debug_allowed {
        return "Debug interfaces enabled — elevated cache/timing exposure".into();
    }
    if score >= 0.85 {
        "Side-channel posture healthy — measured boot and network isolation in place".into()
    } else if score >= 0.65 {
        "Moderate side-channel exposure — review SMT and network policy".into()
    } else {
        "High side-channel exposure — tighten isolation before production secrets".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_lowers_score() {
        let good = SideChannelFactors {
            debug_allowed: false,
            smt_enabled: false,
            measured_boot: true,
            network_isolated: true,
            shared_tenant: false,
        };
        let bad = SideChannelFactors {
            debug_allowed: true,
            ..good.clone()
        };
        assert!(compute_side_channel_score(&good) > compute_side_channel_score(&bad));
    }
}
