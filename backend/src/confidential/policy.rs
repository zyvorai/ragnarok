// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Runtime trust policies for confidential workloads.

use crate::confidential::models::{ConfidentialTee, ConfidentialVmSpec};
use crate::confidential::tee::TeeCapabilities;
use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustPolicy {
    #[serde(default)]
    pub require: Vec<PolicyRequirement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PolicyRequirement {
    ConfidentialCompute,
    SevSnp,
    Tdx,
    SecureBoot,
    SignedImage,
    AttestationRequired,
    NoDebug,
}

impl TrustPolicy {
    pub fn from_env() -> Self {
        let raw = std::env::var("RAGNAROK_TRUST_POLICY").unwrap_or_default();
        if raw.trim().is_empty() {
            return Self::default();
        }
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn default_strict() -> Self {
        Self {
            require: vec![
                PolicyRequirement::ConfidentialCompute,
                PolicyRequirement::AttestationRequired,
            ],
        }
    }

    pub fn evaluate_vm_create(
        &self,
        conf: &ConfidentialVmSpec,
        host_tee: &TeeCapabilities,
    ) -> Result<()> {
        if self.require.is_empty() || !conf.enabled {
            return Ok(());
        }

        let host = &host_tee.host;
        let mut violations = Vec::new();

        for req in &self.require {
            match req {
                PolicyRequirement::ConfidentialCompute if !conf.enabled => {
                    violations.push("confidential_compute not enabled on VM spec");
                }
                PolicyRequirement::SevSnp => {
                    if !matches!(
                        conf.tee,
                        ConfidentialTee::SevSnp | ConfidentialTee::Sev | ConfidentialTee::SevEs
                    ) {
                        violations.push("VM TEE is not SEV-SNP");
                    } else if !host.sev_snp {
                        violations.push("host does not advertise SEV-SNP");
                    }
                }
                PolicyRequirement::Tdx => {
                    if conf.tee != ConfidentialTee::Tdx {
                        violations.push("VM TEE is not TDX");
                    } else if !host.tdx {
                        violations.push("host does not advertise TDX");
                    }
                }
                PolicyRequirement::SecureBoot | PolicyRequirement::NoDebug => {
                    if conf.isolation.debug_allowed {
                        violations.push("debug not allowed by policy");
                    }
                }
                PolicyRequirement::SignedImage => {
                    if conf.image_digest.is_none() {
                        violations.push("signed/measured image digest required");
                    }
                }
                PolicyRequirement::AttestationRequired => {
                    if !conf.attestation.required {
                        violations.push("attestation.required must be true");
                    }
                }
                PolicyRequirement::ConfidentialCompute => {}
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(AppError::ValidationError(format!(
                "Trust policy violation: {}",
                violations.join("; ")
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_policy_requires_attestation() {
        let policy = TrustPolicy::default_strict();
        let mut conf = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };
        conf.attestation.required = false;
        let host = TeeCapabilities::default();
        assert!(policy.evaluate_vm_create(&conf, &host).is_err());
    }
}
