// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Tenant-facing security profiles → RuntimePool + confidential defaults.

use serde::{Deserialize, Serialize};

use super::models::{
    AttestationPolicy, ConfidentialAttestationSpec, ConfidentialIsolationSpec, ConfidentialTee,
    ConfidentialVmSpec,
};
use super::runtime_pool::RuntimePoolSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SecurityProfileId {
    SovereignHigh,
    StandardConfidential,
    Sandbox,
}

impl SecurityProfileId {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sovereign-high" => Some(Self::SovereignHigh),
            "standard-confidential" => Some(Self::StandardConfidential),
            "sandbox" => Some(Self::Sandbox),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SovereignHigh => "sovereign-high",
            Self::StandardConfidential => "standard-confidential",
            Self::Sandbox => "sandbox",
        }
    }

    pub fn default_pool_name(self) -> &'static str {
        match self {
            Self::SovereignHigh => "pool-sovereign-high-snp",
            Self::StandardConfidential => "pool-standard-confidential-snp",
            Self::Sandbox => "pool-sandbox-kata",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedSecurityProfile {
    pub profile: String,
    pub runtime_pool_ref: String,
    pub runtime_class: String,
    pub tee: String,
    pub confidential: ConfidentialVmSpec,
    pub placement_require: Vec<String>,
}

pub fn resolve_profile(
    profile_id: &str,
    pool: &RuntimePoolSpec,
) -> Option<ResolvedSecurityProfile> {
    let profile = SecurityProfileId::parse(profile_id)?;
    let tee = match pool.tee.as_str() {
        "tdx" => ConfidentialTee::Tdx,
        "sev-es" => ConfidentialTee::SevEs,
        "sev" => ConfidentialTee::Sev,
        _ => ConfidentialTee::SevSnp,
    };
    let strict = profile != SecurityProfileId::Sandbox;
    let confidential = ConfidentialVmSpec {
        enabled: profile != SecurityProfileId::Sandbox,
        tee,
        attestation: ConfidentialAttestationSpec {
            required: strict,
            policy: if profile == SecurityProfileId::SovereignHigh {
                AttestationPolicy::Strict
            } else {
                AttestationPolicy::Standard
            },
        },
        isolation: ConfidentialIsolationSpec {
            vtpm: strict,
            encrypted_state: strict,
            debug_allowed: profile == SecurityProfileId::Sandbox,
        },
        ..Default::default()
    };
    let mut placement_require = vec!["confidential".to_string()];
    if profile == SecurityProfileId::SovereignHigh {
        placement_require.push("secureBoot".to_string());
        placement_require.push("measuredBoot".to_string());
    }
    Some(ResolvedSecurityProfile {
        profile: profile.as_str().to_string(),
        runtime_pool_ref: pool.name.clone(),
        runtime_class: pool.runtime_class.clone(),
        tee: pool.tee.clone(),
        confidential,
        placement_require,
    })
}

pub fn builtin_profiles() -> Vec<serde_json::Value> {
    SecurityProfileId::ALL
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.as_str(),
                "defaultPool": p.default_pool_name(),
                "description": p.description(),
            })
        })
        .collect()
}

impl SecurityProfileId {
    const ALL: [SecurityProfileId; 3] = [
        SecurityProfileId::SovereignHigh,
        SecurityProfileId::StandardConfidential,
        SecurityProfileId::Sandbox,
    ];

    fn description(self) -> &'static str {
        match self {
            Self::SovereignHigh => "Maximum assurance — strict attestation, vTPM, encrypted state",
            Self::StandardConfidential => "Default enterprise confidential VM profile",
            Self::Sandbox => "Development sandbox — confidential disabled",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_pool(tee: &str) -> RuntimePoolSpec {
        RuntimePoolSpec {
            name: "pool-test".into(),
            display_name: "Test pool".into(),
            tee: tee.into(),
            runtime_class: "kata-clh-snp".into(),
            workload_kind: "both".into(),
            region: None,
            tenant_refs: vec![],
            gpu: false,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec![],
            node_selector: Default::default(),
        }
    }

    #[test]
    fn parse_and_as_str_round_trip() {
        for id in [
            SecurityProfileId::SovereignHigh,
            SecurityProfileId::StandardConfidential,
            SecurityProfileId::Sandbox,
        ] {
            assert_eq!(SecurityProfileId::parse(id.as_str()), Some(id));
        }
        assert_eq!(SecurityProfileId::parse("not-a-profile"), None);
    }

    #[test]
    fn sovereign_high_requires_strict_attestation_and_boot_placement() {
        let pool = test_pool("sev-snp");
        let resolved = resolve_profile("sovereign-high", &pool).unwrap();
        assert!(resolved.confidential.enabled);
        assert!(resolved.confidential.attestation.required);
        assert_eq!(resolved.confidential.attestation.policy, AttestationPolicy::Strict);
        assert!(resolved.confidential.isolation.vtpm);
        assert!(resolved.placement_require.contains(&"secureBoot".to_string()));
        assert!(resolved.placement_require.contains(&"measuredBoot".to_string()));
    }

    #[test]
    fn sandbox_disables_confidential_and_allows_debug() {
        let pool = test_pool("sev-snp");
        let resolved = resolve_profile("sandbox", &pool).unwrap();
        assert!(!resolved.confidential.enabled);
        assert!(!resolved.confidential.attestation.required);
        assert!(resolved.confidential.isolation.debug_allowed);
        assert!(!resolved.placement_require.contains(&"secureBoot".to_string()));
    }

    #[test]
    fn tee_maps_from_pool() {
        let pool = test_pool("tdx");
        let resolved = resolve_profile("standard-confidential", &pool).unwrap();
        assert_eq!(resolved.confidential.tee, ConfidentialTee::Tdx);
    }

    #[test]
    fn unknown_profile_resolves_to_none() {
        let pool = test_pool("sev-snp");
        assert!(resolve_profile("not-a-real-profile", &pool).is_none());
    }

    #[test]
    fn builtin_profiles_lists_all_three() {
        let profiles = builtin_profiles();
        assert_eq!(profiles.len(), 3);
    }
}
