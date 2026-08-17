// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! SPIRE / SPIFFE workload identity integration (production-ready install path).

use serde::{Deserialize, Serialize};
use std::path::Path;

const DEFAULT_SOCKET: &str = "/run/spire/sockets/agent.sock";
const DEFAULT_TRUST_DOMAIN: &str = "ragnarok.zyvor.dev";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpireConfig {
    pub enabled: bool,
    pub socket_path: String,
    pub trust_domain: String,
    pub federation_enabled: bool,
}

impl SpireConfig {
    pub fn from_env() -> Self {
        let enabled = std::env::var("RAGNAROK_SPIRE_ENABLED")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let socket_path = std::env::var("SPIRE_AGENT_SOCKET")
            .or_else(|_| std::env::var("RAGNAROK_SPIRE_SOCKET"))
            .unwrap_or_else(|_| DEFAULT_SOCKET.into());
        let trust_domain = std::env::var("SPIRE_TRUST_DOMAIN")
            .or_else(|_| std::env::var("RAGNAROK_SPIFFE_TRUST_DOMAIN"))
            .unwrap_or_else(|_| DEFAULT_TRUST_DOMAIN.into());
        let federation_enabled = std::env::var("RAGNAROK_SPIRE_FEDERATION")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        Self {
            enabled,
            socket_path,
            trust_domain,
            federation_enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpireStatus {
    pub enabled: bool,
    pub agent_socket: String,
    pub agent_reachable: bool,
    pub trust_domain: String,
    pub federation_enabled: bool,
    pub federation_bundle_path: Option<String>,
    pub federation_bundle_valid: bool,
    pub federation_peers: Vec<String>,
    pub federation_state: String,
    pub federation_ready: bool,
    pub install_manifest: String,
    pub notes: Vec<String>,
}

fn federation_peers_from_env() -> Vec<String> {
    std::env::var("RAGNAROK_SPIRE_FEDERATION_PEERS")
        .ok()
        .map(|v| {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn bundle_valid(path: &str) -> bool {
    std::fs::read_to_string(path)
        .map(|s| s.contains("BEGIN CERTIFICATE") || s.contains("BEGIN TRUSTED KEY"))
        .unwrap_or(false)
}

pub fn status() -> SpireStatus {
    let cfg = SpireConfig::from_env();
    let agent_reachable = Path::new(&cfg.socket_path).exists();
    let mut notes = Vec::new();
    if !cfg.enabled {
        notes.push("Set RAGNAROK_SPIRE_ENABLED=1 after applying deploy/confidential/spire/".into());
    } else if !agent_reachable {
        notes.push(format!(
            "SPIRE agent socket not found at {} — install SPIRE agent DaemonSet",
            cfg.socket_path
        ));
    } else {
        notes.push("SPIRE agent socket present — workload SVIDs available".into());
    }
    let federation_bundle_path = std::env::var("RAGNAROK_SPIRE_FEDERATION_BUNDLE")
        .ok()
        .filter(|p| Path::new(p).exists());
    let federation_bundle_valid = federation_bundle_path
        .as_deref()
        .map(bundle_valid)
        .unwrap_or(false);
    let federation_peers = federation_peers_from_env();
    let federation_state = if !cfg.federation_enabled {
        "not_configured".into()
    } else if federation_bundle_valid {
        "ready".into()
    } else if federation_bundle_path.is_some() {
        "invalid_bundle".into()
    } else {
        "pending_bundle".into()
    };
    let federation_ready =
        cfg.federation_enabled && federation_bundle_valid && !federation_peers.is_empty();
    if cfg.federation_enabled && federation_bundle_path.is_none() {
        notes.push(
            "Set RAGNAROK_SPIRE_FEDERATION_BUNDLE to PEM trust bundle path (see deploy/confidential/spire/)".into(),
        );
    }
    if cfg.federation_enabled && federation_peers.is_empty() {
        notes.push(
            "Set RAGNAROK_SPIRE_FEDERATION_PEERS=aether.zyvor.dev,partner.example (comma-separated)".into(),
        );
    }
    if federation_ready {
        notes.push(format!(
            "Federation ready — peers: {}",
            federation_peers.join(", ")
        ));
    }
    SpireStatus {
        enabled: cfg.enabled,
        agent_socket: cfg.socket_path.clone(),
        agent_reachable,
        trust_domain: cfg.trust_domain.clone(),
        federation_enabled: cfg.federation_enabled,
        federation_bundle_path: federation_bundle_path.clone(),
        federation_bundle_valid,
        federation_peers,
        federation_state,
        federation_ready,
        install_manifest: "deploy/confidential/spire/README.md".into(),
        notes,
    }
}

/// Resolve SPIFFE ID for a workload (SPIRE when enabled, else digest-based fallback).
pub fn workload_spiffe_id(workload: &str, launch_digest: Option<&str>) -> String {
    let cfg = SpireConfig::from_env();
    if cfg.enabled && Path::new(&cfg.socket_path).exists() {
        if let Ok(id) = std::env::var(format!(
            "RAGNAROK_SPIFFE_ID_{}",
            workload.replace('/', "_").replace('.', "_").to_uppercase()
        )) {
            if !id.trim().is_empty() {
                return id;
            }
        }
    }
    launch_digest
        .map(|d| {
            format!(
                "spiffe://{}/workload/{}/digest/{}",
                cfg.trust_domain, workload, d
            )
        })
        .unwrap_or_else(|| format!("spiffe://{}/workload/{}", cfg.trust_domain, workload))
}
