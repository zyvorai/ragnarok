// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Sovereign cloud mode — BYOK, offline attestation, region lock.

use super::models::ConfidentialVmSpec;
use super::runtime_pool::RuntimePoolSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SovereignConfig {
    pub byok_signing_key: Option<String>,
    pub offline_attestation: bool,
    pub embedded_cert_bundle: Option<String>,
    pub region_lock: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SovereignStatus {
    #[serde(flatten)]
    pub config: SovereignConfig,
    pub air_gap_active: bool,
    pub region_enforcement: bool,
    pub audit_export_available: bool,
    pub federation_air_gap: bool,
}

impl SovereignConfig {
    pub fn from_env() -> Self {
        Self {
            byok_signing_key: std::env::var("RAGNAROK_BYOK_SIGNING_KEY").ok(),
            offline_attestation: std::env::var("RAGNAROK_OFFLINE_ATTESTATION")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
            embedded_cert_bundle: std::env::var("RAGNAROK_CERT_BUNDLE").ok(),
            region_lock: std::env::var("RAGNAROK_REGION_LOCK").ok(),
        }
    }
}

pub fn sovereign_status() -> SovereignStatus {
    let config = SovereignConfig::from_env();
    let air_gap_active = config.offline_attestation
        || config.byok_signing_key.is_some()
        || config.embedded_cert_bundle.is_some();
    SovereignStatus {
        air_gap_active,
        region_enforcement: config.region_lock.is_some(),
        audit_export_available: true,
        federation_air_gap: config.offline_attestation
            && std::env::var("RAGNAROK_SPIRE_FEDERATION")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        config,
    }
}

pub fn enforce_region_lock(conf: &ConfidentialVmSpec, config: &SovereignConfig) -> anyhow::Result<()> {
    let Some(lock) = config.region_lock.as_ref() else {
        return Ok(());
    };
    if !conf.enabled {
        return Ok(());
    }
    if let Some(ref region) = conf.region_lock {
        if region != lock {
            anyhow::bail!(
                "sovereign region lock '{lock}' violated — VM pinned to '{region}'"
            );
        }
    }
    Ok(())
}

/// Enforce RAGNAROK_REGION_LOCK against a runtime pool (Phase 5).
pub fn enforce_pool_region(pool: &RuntimePoolSpec) -> Result<(), String> {
    let config = SovereignConfig::from_env();
    let Some(ref lock) = config.region_lock else {
        return Ok(());
    };
    match &pool.region {
        Some(region) if region == lock => Ok(()),
        Some(region) => Err(format!(
            "Runtime pool region '{region}' violates RAGNAROK_REGION_LOCK={lock}"
        )),
        None => Err(format!(
            "Runtime pool '{}' has no region but RAGNAROK_REGION_LOCK={lock} is set",
            pool.name
        )),
    }
}

pub fn offline_mode_active() -> bool {
    SovereignConfig::from_env().offline_attestation
}
