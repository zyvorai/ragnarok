// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Composite trust scoring for confidential VMs.

use super::attestation::AttestationService;
use super::models::ConfidentialVmSpec;
use super::network::{compute_trust_score, NetworkTrustScore};

pub fn fleet_trust_scores(
    vms: &[(&str, &ConfidentialVmSpec)],
    attestation: &AttestationService,
) -> Vec<NetworkTrustScore> {
    vms.iter()
        .map(|(name, conf)| {
            compute_trust_score(
                name,
                attestation.passed(name),
                if conf.enabled { 1 } else { 0 },
                conf.isolation.debug_allowed,
                conf.image_digest.as_deref(),
            )
        })
        .collect()
}

pub fn requires_attestation(conf: &ConfidentialVmSpec) -> bool {
    conf.enabled && conf.attestation.required
}
