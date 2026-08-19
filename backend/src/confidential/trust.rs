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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confidential::attestation::AttestationReport;
    use tempfile::tempdir;

    #[test]
    fn requires_attestation_only_when_enabled_and_required() {
        let mut conf = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };
        conf.attestation.required = true;
        assert!(requires_attestation(&conf));

        conf.enabled = false;
        assert!(!requires_attestation(&conf));

        conf.enabled = true;
        conf.attestation.required = false;
        assert!(!requires_attestation(&conf));
    }

    #[test]
    fn fleet_trust_scores_reflects_attestation_state() {
        let dir = tempdir().unwrap();
        let svc = AttestationService::new(dir.path().to_path_buf());
        svc.verify(&AttestationReport {
            vm_id: "vm-attested".into(),
            tee: "sev-snp".into(),
            report_b64: "valid-report-payload".into(),
            launch_digest: Some("digest-1".into()),
            firmware_digest: None,
            kernel_digest: None,
            gpu_report_b64: None,
        })
        .unwrap();

        let attested = ConfidentialVmSpec {
            enabled: true,
            image_digest: Some("digest-1".into()),
            ..Default::default()
        };
        let unattested = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };

        let vms = [("vm-attested", &attested), ("vm-unattested", &unattested)];
        let scores = fleet_trust_scores(&vms, &svc);

        assert_eq!(scores.len(), 2);
        assert_eq!(scores[0].workload, "vm-attested");
        assert_eq!(scores[0].attestation_score, 1.0);
        assert_eq!(scores[1].workload, "vm-unattested");
        assert_eq!(scores[1].attestation_score, 0.0);
        assert!(scores[0].composite > scores[1].composite);
    }
}
