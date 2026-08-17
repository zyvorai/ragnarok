// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::services::state_intelligence::StateIntelligence;

/// Rules for per-VM or env default root passwords (`chpasswd` single-line format).
pub fn validate_vm_root_password(s: &str) -> Result<(), &'static str> {
    if s.is_empty() {
        return Ok(());
    }
    if s.len() > 128 {
        return Err("password must be at most 128 characters");
    }
    if s.contains('\n') || s.contains('\r') {
        return Err("password must not contain newlines");
    }
    if s.contains(':') {
        return Err("password must not contain ':'");
    }
    Ok(())
}

/// Single-line OpenSSH public key prefixes we accept for cloud-init.
pub fn is_valid_ssh_public_key_line(key: &str) -> bool {
    if key.contains('\n') || key.contains('\r') {
        return false;
    }
    key.starts_with("ssh-") || key.starts_with("ecdsa-") || key.starts_with("sk-")
}

/// Attestation lifecycle for confidential VMs.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AttestationState {
    NotRequired,
    Pending,
    Passed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VmStatus {
    Running,
    Stopped,
    Paused,
    Starting,
    Stopping,
    Failed,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualMachine {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub status: VmStatus,
    pub cpu: u32,
    pub memory: String,
    pub disk: String,
    pub ip_address: Option<String>,
    pub node: Option<String>,
    pub image: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_intelligence: Option<StateIntelligence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidential: Option<crate::confidential::ConfidentialVmSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation_state: Option<AttestationState>,
    /// Set only in the create-VM response, only when no `initial_root_password` was supplied
    /// and no server-wide default was configured — a random password was generated for this
    /// VM's `root` account and is shown here once. Never populated on subsequent reads.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub generated_root_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVmRequest {
    pub name: String,
    pub namespace: Option<String>,
    pub cpu: u32,
    pub memory: String,
    pub disk: String,
    pub image: String,
    pub network: Option<String>,
    pub auto_start: Option<bool>,
    /// Boot source type: "container_disk" (default), "pvc", "datavolume", "url"
    pub source_type: Option<String>,
    /// PVC name (for source_type="pvc")
    pub pvc_name: Option<String>,
    /// DataVolume name (for source_type="datavolume")
    pub datavolume_name: Option<String>,
    /// Source URL for disk image import (for source_type="url")
    pub source_url: Option<String>,
    /// SSH public keys to inject via cloud-init
    pub ssh_keys: Option<Vec<String>>,
    /// Per-VM root password (overrides `RAGNAROK_VM_INITIAL_PASSWORD` when non-empty after trim).
    #[serde(default)]
    pub initial_root_password: Option<String>,
    /// When `true` (default), cloud-init userdata is stored in a namespaced Secret (`userdata` key)
    /// and the VM references it via `userDataSecretRef`. Set `false` only for debugging.
    #[serde(default)]
    pub cloud_init_use_secret: Option<bool>,
    /// When set, server loads `vm_templates` row and applies CPU/memory/disk/image/network,
    /// `source_type`, `auto_start`, merged SSH keys, and merged labels before creating the VM.
    #[serde(default)]
    pub template_id: Option<String>,
    /// Extra labels merged onto the VM `metadata.labels` (after template labels when using `template_id`).
    #[serde(default)]
    pub labels: Option<serde_json::Value>,
    /// Confidential computing (SEV-SNP / TDX, attestation, vTPM).
    #[serde(default)]
    pub confidential: Option<crate::confidential::ConfidentialVmSpec>,
    /// Tenant-facing profile (sovereign-high, standard-confidential, sandbox).
    #[serde(default)]
    pub security_profile: Option<String>,
    /// Platform runtime pool (resolved from profile when omitted).
    #[serde(default)]
    pub runtime_pool_ref: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VmActionRequest {
    pub force: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SnapshotRequest {
    pub name: String,
    #[allow(dead_code)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CloneVmRequest {
    pub name: String,
    #[allow(dead_code)]
    pub namespace: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VmListResponse {
    pub vms: Vec<VirtualMachine>,
    pub total: usize,
}

impl VirtualMachine {
    pub fn new(name: String, namespace: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            namespace,
            status: VmStatus::Unknown,
            cpu: 1,
            memory: "1Gi".to_string(),
            disk: "10Gi".to_string(),
            ip_address: None,
            node: None,
            image: "".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            state_intelligence: None,
            confidential: None,
            attestation_state: None,
            generated_root_password: None,
        }
    }
}
