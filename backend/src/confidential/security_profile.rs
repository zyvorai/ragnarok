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
