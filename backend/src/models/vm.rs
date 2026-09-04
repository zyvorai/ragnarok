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
    /// Set only in the create-VM response when the VM itself was created successfully but a
    /// non-fatal follow-up step (attaching a security group, provisioning exposure) failed --
    /// the VM is not rolled back for this; retry the specific step via its own endpoint.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub warnings: Option<Vec<String>>,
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
    /// IDs of the caller's saved keyring entries (`ssh_keys` DB table, see
    /// `services::ssh_key_service`) to inject; resolved server-side to public-key strings
    /// and merged with `ssh_keys` (see `routes::vms::apply_ssh_key_ids_if_requested`) so the
    /// keyring works for any API caller, not just the create-VM wizard. IDs that don't
    /// resolve (stale, or belonging to another user) are silently skipped.
    #[serde(default)]
    pub ssh_key_ids: Option<Vec<String>>,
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
    /// Advanced/opt-in: raw `#cloud-config` YAML merged into the server-composed cloud-init
    /// document (guest-agent install, and optionally `chpasswd`/`ssh_authorized_keys`) rather
    /// than replacing it -- see `services::vm_service::merge_cloud_init_custom_data`. Linux
    /// only; ignored for Windows images (sysprep path). Must not redefine
    /// `chpasswd`/`ssh_authorized_keys`/`disable_root`/`ssh_pwauth` -- use `ssh_keys` /
    /// `initial_root_password` for those instead.
    #[serde(default)]
    pub custom_user_data: Option<String>,
    /// Security group IDs to attach at creation time (see
    /// `services::security_group_service`). Both empty and `None` mean "no groups attached,
    /// no enforcement" -- the default, zero-impact behavior for every VM that doesn't opt in.
    #[serde(default)]
    pub security_groups: Option<Vec<String>>,
    /// Opt-in external exposure (NodePort or floating IP via MetalLB LoadBalancer). `None`
    /// (the default) means the VM keeps today's behavior: a private, NAT'd pod-network IP
    /// only, no Service ever created for it.
    #[serde(default)]
    pub exposure: Option<VmExposureSpec>,
    /// Advanced/decoupled: an additive secondary static address rendered into cloud-init's
    /// NoCloud `network-config` -- NOT needed for `exposure` above (Service-based exposure
    /// NATs at the pod, the guest never needs to know its own external address). Only useful
    /// for a future direct-NIC floating-IP model. Boot-time-only (see
    /// `services::vm_service::compose_cloud_init_network_config`); does not cover attaching an
    /// address to an already-running VM.
    #[serde(default)]
    pub static_network: Option<StaticNetworkConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticNetworkConfig {
    pub address: String,
    /// Defaults to 32 (single host route) -- the common floating-IP shape.
    #[serde(default)]
    pub prefix_len: Option<u8>,
    /// Accepted and validated but not currently rendered -- reserved for a future explicit
    /// "replace DHCP" mode; this additive mode never touches the DHCP-provided default route.
    #[serde(default)]
    pub gateway: Option<String>,
    /// Accepted and validated but not currently rendered, same reservation as `gateway`.
    #[serde(default)]
    pub nameservers: Option<Vec<String>>,
    /// Defaults to "eth0".
    #[serde(default)]
    pub interface: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExposureMode {
    NodePort,
    LoadBalancer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExposedPort {
    /// Becomes the Service port's `.name` (e.g. "ssh") -- must be unique within the VM's
    /// exposure spec.
    pub name: String,
    /// Service-facing port. For `mode: NodePort` with `node_port` unset, Kubernetes
    /// auto-assigns the actual external port (see `VmExposureStatus::node_ports`).
    pub port: u16,
    /// VM-side port; defaults to `port` when omitted.
    #[serde(default)]
    pub target_port: Option<u16>,
    #[serde(default = "default_exposed_port_protocol")]
    pub protocol: String,
    /// Explicit NodePort request (30000-32767 by default cluster config); `None` lets
    /// Kubernetes auto-assign. Ignored for `mode: LoadBalancer`.
    #[serde(default)]
    pub node_port: Option<u16>,
}

fn default_exposed_port_protocol() -> String {
    "TCP".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmExposureSpec {
    pub mode: ExposureMode,
    pub ports: Vec<ExposedPort>,
    /// MetalLB address-pool name (`metallb.io/address-pool` annotation); only meaningful
    /// for `mode: LoadBalancer`. `None` lets MetalLB pick its default pool.
    #[serde(default)]
    pub metallb_pool: Option<String>,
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
            warnings: None,
        }
    }
}
