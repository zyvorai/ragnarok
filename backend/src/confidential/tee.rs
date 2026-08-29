// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! TEE capability detection on the Ragnarok API host.

use serde::{Deserialize, Serialize};
use std::path::Path;

use super::models::ConfidentialTee;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeeCapabilities {
    pub host: HostTeeStatus,
    pub clusters: Vec<ClusterTeeStatus>,
    #[serde(default)]
    pub supported_runtime_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HostTeeStatus {
    pub sev_device: bool,
    pub sev_snp: bool,
    pub tdx: bool,
    pub dev_sev_path: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterTeeStatus {
    pub cluster: String,
    pub nodes_with_snp: u32,
    pub nodes_with_tdx: u32,
    pub total_nodes: u32,
    pub labels: Vec<String>,
}

pub fn probe_host_tee() -> HostTeeStatus {
    let mut status = HostTeeStatus::default();
    let sev_path = Path::new("/dev/sev");
    let sev_guest_path = Path::new("/dev/sev-guest");

    if sev_path.exists() || sev_guest_path.exists() {
        status.sev_device = true;
        status.dev_sev_path = Some(if sev_guest_path.exists() {
            "/dev/sev-guest".into()
        } else {
            "/dev/sev".into()
        });
    }

    let snp_env = std::env::var("RAGNAROK_TEE_SNP")
        .or_else(|_| std::env::var("AXIOM_TEE_SNP"))
        .or_else(|_| std::env::var("AETHER_TEE_SNP"))
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if snp_env {
        status.sev_snp = true;
        status
            .notes
            .push("SNP enabled via RAGNAROK_TEE_SNP / AXIOM_TEE_SNP".into());
    } else if status.sev_device {
        status.sev_snp = std::fs::read_to_string("/proc/cpuinfo")
            .map(|s| s.to_lowercase().contains("sev_snp"))
            .unwrap_or(false);
    }

    if std::env::var("RAGNAROK_TEE_TDX")
        .or_else(|_| std::env::var("AXIOM_TEE_TDX"))
        .or_else(|_| std::env::var("AETHER_TEE_TDX"))
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
        || Path::new("/sys/firmware/tdx/seam").exists()
    {
        status.tdx = true;
    }

    if !status.sev_device && !status.tdx {
        status
            .notes
            .push("No TEE devices on API host — set RAGNAROK_TEE_SNP=1 for dev simulation".into());
    }

    status
}

/// Kata / CLH runtime classes advertised for composite deployments (Axiom path).
pub fn supported_runtime_classes() -> Vec<String> {
    vec![
        "kata-clh-snp".into(),
        "kata-clh-tdx".into(),
        "kata-clh-gpu-snp".into(),
        "kata-qemu-snp".into(),
        "kata-qemu-tdx".into(),
    ]
}

pub fn capabilities_with_inventory(
    host: HostTeeStatus,
    clusters: Vec<ClusterTeeStatus>,
) -> TeeCapabilities {
    TeeCapabilities {
        host,
        clusters,
        supported_runtime_classes: supported_runtime_classes(),
    }
}

pub fn tee_node_selector(tee: ConfidentialTee) -> std::collections::BTreeMap<String, String> {
    use std::collections::BTreeMap;
    let mut sel = BTreeMap::new();
    match tee {
        ConfidentialTee::SevSnp => {
            sel.insert("node.kubernetes.io/sev-snp".into(), "true".into());
        }
        ConfidentialTee::Sev | ConfidentialTee::SevEs => {
            sel.insert("feature.node.kubernetes.io/sev".into(), "true".into());
        }
        ConfidentialTee::Tdx => {
            sel.insert("feature.node.kubernetes.io/tdx".into(), "true".into());
        }
    }
    sel
}
