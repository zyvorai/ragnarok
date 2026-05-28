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
        let violations = self.collect_violations(conf, host_tee);
        if violations.is_empty() {
            Ok(())
        } else {
            Err(AppError::ValidationError(format!(
                "Trust policy violation: {}",
                violations.join("; ")
            )))
        }
    }

    pub fn collect_violations(
        &self,
        conf: &ConfidentialVmSpec,
        host_tee: &TeeCapabilities,
    ) -> Vec<String> {
        if self.require.is_empty() || !conf.enabled {
            return vec![];
        }

        let host = &host_tee.host;
        let mut violations = Vec::new();

        for req in &self.require {
            match req {
                PolicyRequirement::ConfidentialCompute if !conf.enabled => {
                    violations.push("confidential_compute not enabled on VM spec".into());
                }
                PolicyRequirement::SevSnp => {
                    if !matches!(
                        conf.tee,
                        ConfidentialTee::SevSnp | ConfidentialTee::Sev | ConfidentialTee::SevEs
                    ) {
                        violations.push("VM TEE is not SEV-SNP".into());
                    } else if !host.sev_snp {
                        violations.push("host does not advertise SEV-SNP".into());
                    }
                }
                PolicyRequirement::Tdx => {
                    if conf.tee != ConfidentialTee::Tdx {
                        violations.push("VM TEE is not TDX".into());
                    } else if !host.tdx {
                        violations.push("host does not advertise TDX".into());
                    }
                }
                PolicyRequirement::SecureBoot | PolicyRequirement::NoDebug => {
                    if conf.isolation.debug_allowed {
                        violations.push("debug not allowed by policy".into());
                    }
                }
                PolicyRequirement::SignedImage => {
                    if conf.image_digest.is_none() {
                        violations.push("signed/measured image digest required".into());
                    }
                }
                PolicyRequirement::AttestationRequired => {
                    if !conf.attestation.required {
                        violations.push("attestation.required must be true".into());
                    }
                }
                PolicyRequirement::ConfidentialCompute => {}
            }
        }
        violations
    }

    pub fn parse(raw: &str) -> std::result::Result<Self, String> {
        if raw.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(raw).map_err(|e| format!("invalid trust policy JSON: {e}"))
    }

    pub fn validate_against_vm(
        policy: &Self,
        conf: &ConfidentialVmSpec,
        host_tee: &TeeCapabilities,
    ) -> TrustPolicyValidation {
        let violations = policy.collect_violations(conf, host_tee);
        TrustPolicyValidation {
            valid: violations.is_empty(),
            violations,
            policy: policy.clone(),
        }
    }

    pub fn validate_json(
        raw: &str,
        conf: &ConfidentialVmSpec,
        host_tee: &TeeCapabilities,
    ) -> TrustPolicyValidation {
        match Self::parse(raw) {
            Ok(policy) => Self::validate_against_vm(&policy, conf, host_tee),
            Err(e) => TrustPolicyValidation {
                valid: false,
                violations: vec![e],
                policy: Self::default(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustPolicyValidation {
    pub valid: bool,
    pub violations: Vec<String>,
    pub policy: TrustPolicy,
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
