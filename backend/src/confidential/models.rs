// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Confidential VM specification (Ragnarok native; mirrors Aether `confidential` block).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialVmSpec {
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_tee")]
    pub tee: ConfidentialTee,
    #[serde(default)]
    pub attestation: ConfidentialAttestationSpec,
    #[serde(default)]
    pub isolation: ConfidentialIsolationSpec,
    #[serde(default)]
    pub secrets: ConfidentialSecretsSpec,
    #[serde(default)]
    pub image_digest: Option<String>,
    #[serde(default)]
    pub region_lock: Option<String>,
}

fn default_tee() -> ConfidentialTee {
    ConfidentialTee::SevSnp
}

fn default_api_version() -> String {
    "v1".into()
}

impl Default for ConfidentialVmSpec {
    fn default() -> Self {
        Self {
            api_version: default_api_version(),
            enabled: false,
            tee: default_tee(),
            attestation: ConfidentialAttestationSpec::default(),
            isolation: ConfidentialIsolationSpec::default(),
            secrets: ConfidentialSecretsSpec::default(),
            image_digest: None,
            region_lock: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ConfidentialTee {
    Sev,
    SevEs,
    #[default]
    SevSnp,
    Tdx,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialAttestationSpec {
    #[serde(default)]
    pub required: bool,
    #[serde(default = "default_attestation_policy")]
    pub policy: AttestationPolicy,
}

impl Default for ConfidentialAttestationSpec {
    fn default() -> Self {
        Self {
            required: false,
            policy: default_attestation_policy(),
        }
    }
}

fn default_attestation_policy() -> AttestationPolicy {
    AttestationPolicy::Strict
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AttestationPolicy {
    #[default]
    Strict,
    Standard,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialIsolationSpec {
    #[serde(default = "default_true")]
    pub vtpm: bool,
    #[serde(default = "default_true")]
    pub encrypted_state: bool,
    #[serde(default)]
    pub debug_allowed: bool,
}

fn default_true() -> bool {
    true
}

impl Default for ConfidentialIsolationSpec {
    fn default() -> Self {
        Self {
            vtpm: true,
            encrypted_state: true,
            debug_allowed: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialSecretsSpec {
    #[serde(default = "default_release_policy")]
    pub release_policy: SecretReleasePolicy,
    #[serde(default = "default_provider")]
    pub provider: SecretProvider,
    #[serde(default)]
    pub names: Vec<String>,
}

fn default_release_policy() -> SecretReleasePolicy {
    SecretReleasePolicy::AttestGated
}

fn default_provider() -> SecretProvider {
    SecretProvider::Vault
}

impl Default for ConfidentialSecretsSpec {
    fn default() -> Self {
        Self {
            release_policy: default_release_policy(),
            provider: default_provider(),
            names: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SecretReleasePolicy {
    #[default]
    AttestGated,
    Immediate,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SecretProvider {
    #[default]
    Vault,
    AwsKms,
    AzureKv,
    Kbs,
}
