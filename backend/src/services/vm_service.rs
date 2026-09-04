// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::{
    is_valid_ssh_public_key_line, validate_vm_root_password, CreateVmRequest, VirtualMachine,
    VmStatus,
};
use crate::services::cluster_manager::ClusterManager;
use crate::services::state_intelligence::StateIntelligenceService;
use k8s_openapi::api::core::v1::Secret;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{Api, DeleteParams, PostParams};
use kube::Client;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use tracing::info;

static VM_NAME_RE: OnceLock<regex::Regex> = OnceLock::new();
static MEMORY_RE: OnceLock<regex::Regex> = OnceLock::new();

fn vm_name_regex() -> &'static regex::Regex {
    VM_NAME_RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9][a-z0-9\-]*[a-z0-9]$|^[a-z0-9]$")
            .expect("VM name regex is valid")
    })
}

fn memory_regex() -> &'static regex::Regex {
    MEMORY_RE.get_or_init(|| {
        regex::Regex::new(r"^\d+(Mi|Gi|Ki|M|G|K)$").expect("Memory format regex is valid")
    })
}

/// Kubernetes Secret name holding cloud-init `userdata` for this VM (same namespace as the VM).
pub fn cloud_init_secret_name(vm_name: &str) -> String {
    format!("{vm_name}-ragnarok-ci")
}

/// Kubernetes Secret name holding the sysprep `autounattend.xml` for a Windows VM.
pub fn sysprep_secret_name(vm_name: &str) -> String {
    format!("{vm_name}-ragnarok-sysprep")
}

fn validate_create_request(req: &CreateVmRequest) -> Result<()> {
    if req.name.is_empty() {
        return Err(AppError::ValidationError(
            "VM name cannot be empty".to_string(),
        ));
    }

    if !vm_name_regex().is_match(&req.name) {
        return Err(AppError::ValidationError(
            "VM name must be lowercase alphanumeric with hyphens, starting and ending with alphanumeric".to_string()
        ));
    }

    if req.name.len() > 63 {
        return Err(AppError::ValidationError(
            "VM name must be 63 characters or fewer".to_string(),
        ));
    }

    if req.cpu == 0 {
        return Err(AppError::ValidationError(
            "CPU must be at least 1".to_string(),
        ));
    }

    if req.cpu > 64 {
        return Err(AppError::ValidationError(
            "CPU must be 64 or fewer".to_string(),
        ));
    }

    if req.memory.is_empty() {
        return Err(AppError::ValidationError(
            "Memory cannot be empty".to_string(),
        ));
    }

    if !memory_regex().is_match(&req.memory) {
        return Err(AppError::ValidationError(
            "Memory must be in format like '4Gi', '512Mi', etc.".to_string(),
        ));
    }

    if req.disk.is_empty() {
        return Err(AppError::ValidationError(
            "Disk size cannot be empty".to_string(),
        ));
    }

    if !memory_regex().is_match(&req.disk) {
        return Err(AppError::ValidationError(
            "Disk size must be in format like '20Gi', '100Gi', etc.".to_string(),
        ));
    }

    if req.image.is_empty() {
        return Err(AppError::ValidationError(
            "Image cannot be empty".to_string(),
        ));
    }

    if req.image.len() > 255 {
        return Err(AppError::ValidationError(
            "Image reference must be 255 characters or fewer".to_string(),
        ));
    }

    if let Some(ref p) = req.initial_root_password {
        let t = p.trim();
        if !t.is_empty() {
            validate_vm_root_password(t)
                .map_err(|e| AppError::ValidationError(format!("initial_root_password: {e}")))?;
        }
    }

    Ok(())
}

/// Per-VM password (trimmed, if non-empty) takes precedence over the server-wide default.
fn effective_password(req_password: Option<&str>, server_default: Option<&str>) -> Option<String> {
    req_password
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| server_default.map(str::to_string))
}

/// systemd unit for the baked-in `zyvor-guest-agent` binary, verbatim from GuestKit's own
/// reference cloud-init snippet (`kubevirt_guest_agent.rs::ZYVOR_AGENT_UNIT`).
const ZYVOR_AGENT_UNIT: &str = "[Unit]
Description=Zyvor VM Tools Guest Agent
After=network-online.target
Wants=network-online.target
ConditionPathExists=/dev/virtio-ports/org.qemu.guest_agent.0

[Service]
ExecStart=/usr/local/bin/zyvor-guest-agent
Restart=always
RestartSec=5
User=root
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target";

/// Builds `#cloud-config` user-data: optional root password (server, per-VM, or freshly
/// generated) plus optional SSH keys, and -- unconditionally, on every VM -- installation of
/// the FluxVM/GuestKit guest agent (`zyvor-guest-agent`), pointed at this backend's own
/// push endpoints (see routes/guestkit_agent.rs). `namespace`/`vm_name` let the agent
/// self-identify on `/api/v1/guest-agents/register`.
fn compose_cloud_init_user_data(
    req: &CreateVmRequest,
    pwd: Option<&str>,
    namespace: &str,
    guestkit_base_url: &str,
    guestkit_bootstrap_token: Option<&str>,
) -> Result<Option<String>> {
    let keys = req.ssh_keys.as_ref().filter(|v| !v.is_empty());

    let mut lines = vec!["#cloud-config".to_string()];

    if let Some(pw) = pwd {
        lines.extend([
            "disable_root: false".to_string(),
            "ssh_pwauth: true".to_string(),
            "chpasswd:".to_string(),
            "  list: |".to_string(),
            format!("    root:{pw}"),
            "  expire: false".to_string(),
        ]);
    }

    if let Some(ssh_keys) = keys {
        for key in ssh_keys {
            if !is_valid_ssh_public_key_line(key) {
                return Err(AppError::ValidationError(
                    "Each SSH public key must be a single line starting with ssh-, ecdsa-, or sk-"
                        .to_string(),
                ));
            }
        }
        lines.push("ssh_authorized_keys:".to_string());
        for key in ssh_keys {
            lines.push(format!("  - {key}"));
        }
    }

    lines.push("packages:".to_string());
    lines.push("  - qemu-guest-agent".to_string());
    lines.push("write_files:".to_string());
    lines.push("  - path: /etc/systemd/system/zyvor-guest-agent.service".to_string());
    lines.push("    permissions: '0644'".to_string());
    lines.push("    content: |".to_string());
    for unit_line in ZYVOR_AGENT_UNIT.lines() {
        lines.push(format!("      {unit_line}"));
    }
    lines.push("  - path: /etc/zyvor/guest-agent.toml".to_string());
    lines.push("    permissions: '0600'".to_string());
    lines.push("    content: |".to_string());
    lines.push(format!("      zeus_url = \"{guestkit_base_url}\""));
    lines.push(format!("      namespace = \"{namespace}\""));
    lines.push(format!("      vm_name = \"{}\"", req.name));
    if let Some(token) = guestkit_bootstrap_token {
        lines.push(format!("      bootstrap_token = \"{token}\""));
    }
    lines.push("runcmd:".to_string());
    lines.push(format!(
        "  - curl -fsSL -o /usr/local/bin/zyvor-guest-agent '{guestkit_base_url}/api/v1/guestkit/agent-binary/linux/amd64' || true"
    ));
    lines.push("  - chmod 755 /usr/local/bin/zyvor-guest-agent".to_string());
    lines.push("  - systemctl daemon-reload".to_string());
    lines.push("  - systemctl enable --now zyvor-guest-agent".to_string());
    lines.push("  - systemctl enable --now qemu-guest-agent || true".to_string());
    // Defensive: the browser SSH console (routes/console.rs::handle_ssh) pushes an
    // ephemeral key into ~/.ssh/authorized_keys via the guest agent at connect time,
    // which needs this directory to already exist -- a VM created with neither
    // `ssh_keys` nor a password (so neither cloud-init path above creates it) would
    // otherwise fail that push on its first SSH console connection.
    lines.push("  - mkdir -p /root/.ssh && chmod 700 /root/.ssh".to_string());

    Ok(Some(lines.join("\n")))
}

/// Top-level `#cloud-config` keys this service itself manages via `compose_cloud_init_user_data`
/// -- `custom_user_data` may not redefine these (see `merge_cloud_init_custom_data`).
const RAGNAROK_MANAGED_CLOUD_INIT_KEYS: &[&str] =
    &["chpasswd", "ssh_authorized_keys", "disable_root", "ssh_pwauth"];
/// List-valued keys unioned (rather than overridden) when merging custom cloud-init data --
/// the required entries are appended last so the guest-agent install always runs even if a
/// custom `runcmd` step fails (cloud-init logs and continues past a failing step by default).
const UNION_CLOUD_INIT_LIST_KEYS: &[&str] = &["packages", "write_files", "runcmd"];

/// Merges `custom` (user-supplied `#cloud-config` YAML, `CreateVmRequest::custom_user_data`)
/// with `required` (this service's own composed stanza from `compose_cloud_init_user_data`)
/// into one final document. Any top-level key in `custom` that isn't one of
/// [`UNION_CLOUD_INIT_LIST_KEYS`] overrides/adds to `required`'s; the union keys are combined
/// (custom entries first, required last). Fails closed -- rejects rather than silently picking
/// a winner -- if `custom` redefines a key in [`RAGNAROK_MANAGED_CLOUD_INIT_KEYS`]; callers
/// should use the structured `initial_root_password`/`ssh_keys` request fields for those
/// instead. This is also the one place that ever sees the actual composed cloud-init text for a
/// Secret-backed VM: `security_service::check_cloud_init_credentials` only sees
/// `{"secretRef": {...}}` post-hoc, so a lightweight credential heuristic runs here too.
fn merge_cloud_init_custom_data(required: &str, custom: &str) -> Result<String> {
    let required_doc: serde_yaml::Value = serde_yaml::from_str(required).map_err(|e| {
        AppError::Internal(format!("internal cloud-init document is not valid YAML: {e}"))
    })?;
    let custom_doc: serde_yaml::Value = serde_yaml::from_str(custom).map_err(|e| {
        AppError::ValidationError(format!("custom_user_data is not valid YAML: {e}"))
    })?;

    let Some(custom_map) = custom_doc.as_mapping() else {
        return Err(AppError::ValidationError(
            "custom_user_data must be a #cloud-config YAML mapping (key: value pairs) at the top level"
                .to_string(),
        ));
    };
    let required_map = required_doc.as_mapping().cloned().unwrap_or_default();

    for key in RAGNAROK_MANAGED_CLOUD_INIT_KEYS {
        if custom_map.contains_key(serde_yaml::Value::String((*key).to_string())) {
            return Err(AppError::ValidationError(format!(
                "custom_user_data must not redefine '{key}' -- use the initial_root_password/ssh_keys request fields instead"
            )));
        }
    }

    if custom_map.contains_key(serde_yaml::Value::String("password".to_string())) {
        tracing::warn!(
            "custom_user_data for a VM contains a top-level 'password' key -- possible plaintext credential in cloud-init"
        );
    }

    let mut merged = required_map.clone();
    for (k, v) in custom_map.iter() {
        let key_str = k.as_str().unwrap_or_default();
        if UNION_CLOUD_INIT_LIST_KEYS.contains(&key_str) {
            let mut combined = v.as_sequence().cloned().unwrap_or_default();
            if let Some(req_seq) = required_map.get(k).and_then(|rv| rv.as_sequence()) {
                combined.extend(req_seq.iter().cloned());
            }
            merged.insert(k.clone(), serde_yaml::Value::Sequence(combined));
        } else {
            merged.insert(k.clone(), v.clone());
        }
    }

    let body = serde_yaml::to_string(&serde_yaml::Value::Mapping(merged)).map_err(|e| {
        AppError::Internal(format!("failed to serialize merged cloud-init document: {e}"))
    })?;
    Ok(format!(
        "#cloud-config\n{}",
        body.strip_prefix("---\n").unwrap_or(&body)
    ))
}

/// Builds NoCloud network-config v2 YAML for an *additive secondary address* on top of the
/// interface's existing DHCP configuration -- deliberately does NOT disable DHCP, so the
/// default route/DNS the guest already gets from it is untouched (zero risk of losing
/// connectivity). Returns `None` when `cfg` is `None` (the default for every VM today) --
/// callers must skip attaching any `networkData` key in that case, leaving KubeVirt's default
/// masquerade+DHCP path completely unchanged.
///
/// Boot-time-only: NoCloud network-config is read once, at first boot on a fresh instance-id
/// -- this does not cover attaching an address to an already-running VM (that would need
/// either a forced reboot with a rewritten Secret, or live in-guest reconfiguration via the
/// already-installed `zyvor-guest-agent`).
fn compose_cloud_init_network_config(
    cfg: Option<&crate::models::StaticNetworkConfig>,
) -> Result<Option<String>> {
    let Some(cfg) = cfg else {
        return Ok(None);
    };

    let address: std::net::IpAddr = cfg.address.parse().map_err(|_| {
        AppError::ValidationError(format!(
            "static_network.address '{}' is not a valid IP",
            cfg.address
        ))
    })?;
    let max_bits = if address.is_ipv4() { 32 } else { 128 };
    let prefix_len = cfg.prefix_len.unwrap_or(32);
    if prefix_len == 0 || prefix_len > max_bits {
        return Err(AppError::ValidationError(format!(
            "static_network.prefix_len must be 1-{max_bits}"
        )));
    }
    // Accepted and validated so a caller gets a clear error now rather than silent
    // acceptance, but -- per this function's doc comment -- neither is rendered below: this
    // additive mode never touches DHCP's own default route/DNS.
    if let Some(gw) = &cfg.gateway {
        gw.parse::<std::net::IpAddr>().map_err(|_| {
            AppError::ValidationError(format!("static_network.gateway '{gw}' is not a valid IP"))
        })?;
    }
    if let Some(nameservers) = &cfg.nameservers {
        for ns in nameservers {
            ns.parse::<std::net::IpAddr>().map_err(|_| {
                AppError::ValidationError(format!(
                    "static_network.nameservers entry '{ns}' is not a valid IP"
                ))
            })?;
        }
    }

    let iface = cfg.interface.as_deref().unwrap_or("eth0");
    let lines = [
        "version: 2".to_string(),
        "ethernets:".to_string(),
        format!("  {iface}:"),
        "    dhcp4: true".to_string(),
        "    addresses:".to_string(),
        format!("      - {}/{}", cfg.address, prefix_len),
    ];
    Ok(Some(lines.join("\n")))
}

enum CloudInitAttachment {
    Inline {
        user_data: String,
        network_data: Option<String>,
    },
    Secret {
        secret_name: String,
        /// The Secret already carries a `networkdata` key (set via `put_cloud_init_secret`) --
        /// this only tells the consumer whether to *also* emit `networkDataSecretRef` (a field
        /// independent of `secretRef` in KubeVirt's schema, even though both point at the same
        /// object here) so KubeVirt actually mounts and reads that key.
        has_network_data: bool,
    },
}

/// Heuristic Windows-guest detection from the requested container-disk/PVC/DataVolume image
/// reference (no OS field exists on `CreateVmRequest` today). Deliberately conservative --
/// false negatives just mean a Windows VM gets the (harmless, no-op) Linux cloud-init path
/// instead; false positives would attach an unattend.xml sysprep drive to a Linux VM, which
/// Linux images simply ignore (no cloud-init consumer for the `sysprep` CD-ROM).
fn is_windows_image(image: &str) -> bool {
    let lower = image.to_lowercase();
    lower.contains("windows") || lower.contains("win-server") || lower.contains("winserver")
}

/// UNVERIFIED -- ported from GuestKit's own Windows install script
/// (`kubevirt_guest_agent.rs::windows_install_script`) and never booted against a real Windows
/// guest in this session (no Windows VM image was available to test with; see the plan's
/// Windows-support item). Windows KubeVirt guests use a `sysprep` (autounattend.xml) CD-ROM
/// for first-boot provisioning instead of cloud-init; this composes that XML with a
/// `specialize`-pass `RunSynchronousCommand` (runs as SYSTEM, before any user session, so it
/// doesn't depend on autologon config) invoking a `-EncodedCommand` PowerShell block that
/// writes `guest-agent.toml` and installs `zyvor-guest-agent.exe` as a Windows service --
/// the exact same config format and install shape the real agent binary already expects on
/// Windows (see GuestKit's `templates/agent/guest-agent-windows.toml`). No baked-in Windows
/// binary ships yet (only the Linux target is cross-built by the deploy pipeline), so
/// `agent-binary/windows/amd64` 404s until that's built separately -- the `Invoke-WebRequest`
/// step below fails soft in that case (caught, doesn't block boot) exactly like the Linux
/// `curl ... || true`.
fn compose_windows_unattend(
    namespace: &str,
    vm_name: &str,
    guestkit_base_url: &str,
    guestkit_bootstrap_token: Option<&str>,
) -> String {
    let bootstrap_line = guestkit_bootstrap_token
        .map(|t| format!("\nbootstrap_token = \"{t}\""))
        .unwrap_or_default();
    let config_toml = format!(
        "zeus_url = \"{guestkit_base_url}\"\nnamespace = \"{namespace}\"\nvm_name = \"{vm_name}\"{bootstrap_line}"
    );
    let script = format!(
        r#"$ErrorActionPreference='Stop'
New-Item -ItemType Directory -Force -Path 'C:\ProgramData\zyvor' | Out-Null
Set-Content -Path 'C:\ProgramData\zyvor\guest-agent.toml' -Value @'
{config_toml}
'@
try {{
$InstallDir = "$env:ProgramFiles\Zyvor\VM Tools"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$agentPath = Join-Path $InstallDir 'zyvor-guest-agent.exe'
Invoke-WebRequest -Uri '{guestkit_base_url}/api/v1/guestkit/agent-binary/windows/amd64' -OutFile $agentPath -UseBasicParsing
$svcName = 'ZyvorGuestAgent'
if (Get-Service -Name $svcName -ErrorAction SilentlyContinue) {{ Stop-Service -Name $svcName -Force -ErrorAction SilentlyContinue; sc.exe delete $svcName | Out-Null; Start-Sleep -Seconds 2 }}
New-Service -Name $svcName -BinaryPathName "`"$agentPath`" --service" -DisplayName 'Zyvor VM Tools Guest Agent' -StartupType Automatic | Out-Null
Start-Service -Name $svcName
}} catch {{ }}
"#
    );
    let encoded = powershell_encoded_command(&script);
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Deployment" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add">
          <Order>1</Order>
          <Path>powershell.exe -NoProfile -ExecutionPolicy Bypass -EncodedCommand {encoded}</Path>
        </RunSynchronousCommand>
      </RunSynchronous>
    </component>
  </settings>
</unattend>
"#
    )
}

/// `powershell.exe -EncodedCommand` expects base64 of the script in UTF-16LE -- PowerShell's
/// own recommended way to pass a multi-line/quoted script through a single command-line
/// argument without fighting XML/shell escaping.
fn powershell_encoded_command(script: &str) -> String {
    use base64::Engine;
    let utf16le: Vec<u8> = script
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    base64::engine::general_purpose::STANDARD.encode(utf16le)
}

pub use crate::namespace_scope::{NamespaceScope, VmListScope};

pub struct VmService {
    clusters: std::sync::Arc<ClusterManager>,
    /// Injected into new VMs via cloud-init (`root` + `chpasswd`) when `Some`.
    vm_initial_password: Option<String>,
    /// Base URL for the GuestKit agent's push endpoints, baked into every VM's cloud-init.
    guestkit_agent_base_url: String,
    /// Shared secret the guest agent presents on register; `None` disables the check.
    guestkit_bootstrap_token: Option<String>,
}

impl VmService {
    pub fn new(
        clusters: std::sync::Arc<ClusterManager>,
        vm_initial_password: Option<String>,
        guestkit_agent_base_url: String,
        guestkit_bootstrap_token: Option<String>,
    ) -> Self {
        Self {
            clusters,
            vm_initial_password,
            guestkit_agent_base_url,
            guestkit_bootstrap_token,
        }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    /// Access the Kubernetes client for a cluster (default when `cluster_id` is None).
    pub async fn kube_client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.client(cluster_id).await
    }

    /// List all VMs in a specific namespace.
    /// Falls back to "default" namespace if none is provided.
    /// Note: callers should pass the configured default namespace from AppConfig.
    pub async fn list_vms(
        &self,
        cluster_id: Option<&str>,
        namespace: Option<&str>,
    ) -> Result<Vec<VirtualMachine>> {
        let ns = namespace.unwrap_or("default");
        let client = self.client(cluster_id).await?;

        let kube_vms = virt::list_vms(client.clone(), ns).await?;

        // Fetch VMI details in parallel instead of sequentially (avoids N+1)
        let client_for_convert = client.clone();
        let futures: Vec<_> = kube_vms
            .into_iter()
            .map(|kube_vm| {
                let c = client_for_convert.clone();
                self.convert_vm_with_vmi(c, kube_vm, ns)
            })
            .collect();

        let vms = futures_util::future::join_all(futures).await;

        Ok(vms)
    }

    /// List VMs according to namespace scope (cluster-wide or explicit namespaces).
    pub async fn list_vms_with_scope(
        &self,
        cluster_id: Option<&str>,
        scope: NamespaceScope,
    ) -> Result<Vec<VirtualMachine>> {
        let client = self.client(cluster_id).await?;
        let kube_vms = crate::kube::scoped_list::list_vms(client.clone(), &scope).await?;

        let client_for_convert = client.clone();
        let futures: Vec<_> = kube_vms
            .into_iter()
            .map(|kube_vm| {
                let c = client_for_convert.clone();
                // Namespace comes from kube_vm.metadata; fallback only if missing.
                self.convert_vm_with_vmi(c, kube_vm, "default")
            })
            .collect();

        Ok(futures_util::future::join_all(futures).await)
    }

    /// Get a specific VM by name
    pub async fn get_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<VirtualMachine> {
        let client = self.client(cluster_id).await?;
        let kube_vm = virt::get_vm(client.clone(), namespace, name).await?;
        Ok(self.convert_vm_with_vmi(client, kube_vm, namespace).await)
    }

    /// Create a new VM. Namespace must be provided (routes fill in config default).
    pub async fn create_vm(
        &self,
        cluster_id: Option<&str>,
        req: CreateVmRequest,
        namespace: &str,
    ) -> Result<VirtualMachine> {
        let client = self.client(cluster_id).await?;
        let namespace = namespace.to_string();
        info!("Creating VM: {}/{}", namespace, req.name);

        // Validate request
        validate_create_request(&req)?;

        // No per-request or server-wide password configured: generate a random one so the
        // VM never ships with a predictable credential. Returned once in the API response.
        let mut generated_root_password: Option<String> = None;
        let effective_password = self.configured_root_password(&req).or_else(|| {
            let p = uuid::Uuid::new_v4().simple().to_string();
            generated_root_password = Some(p.clone());
            Some(p)
        });

        let is_windows = is_windows_image(&req.image);

        let (cloud_init, sysprep_secret) = if is_windows {
            // Windows guests use a sysprep (autounattend.xml) CD-ROM instead of cloud-init --
            // see compose_windows_unattend's doc comment for the unverified caveat.
            let xml = compose_windows_unattend(
                &namespace,
                &req.name,
                &self.guestkit_agent_base_url,
                self.guestkit_bootstrap_token.as_deref(),
            );
            let secret_name = sysprep_secret_name(&req.name);
            self.put_sysprep_secret(&client, &namespace, &secret_name, &req.name, &xml)
                .await?;
            (None, Some(secret_name))
        } else {
            let mut userdata = compose_cloud_init_user_data(
                &req,
                effective_password.as_deref(),
                &namespace,
                &self.guestkit_agent_base_url,
                self.guestkit_bootstrap_token.as_deref(),
            )?;
            if let Some(custom) = req.custom_user_data.as_deref().filter(|c| !c.trim().is_empty())
            {
                userdata = userdata
                    .map(|ud| merge_cloud_init_custom_data(&ud, custom))
                    .transpose()?;
            }
            let network_data = compose_cloud_init_network_config(req.static_network.as_ref())?;
            let confidential_vm = req
                .confidential
                .as_ref()
                .map(|c| c.enabled)
                .unwrap_or(false);
            // KubeVirt admission validates userData inline more reliably than Secret refs for TEE VMs.
            let use_secret = req.cloud_init_use_secret.unwrap_or(true) && !confidential_vm;
            let cloud_init = match userdata {
                None => None,
                Some(ud) if use_secret => {
                    let secret_name = cloud_init_secret_name(&req.name);
                    let has_network_data = network_data.is_some();
                    match self
                        .put_cloud_init_secret(
                            &client,
                            &namespace,
                            &secret_name,
                            &req.name,
                            &ud,
                            network_data.as_deref(),
                        )
                        .await
                    {
                        Ok(()) => Some(CloudInitAttachment::Secret {
                            secret_name,
                            has_network_data,
                        }),
                        Err(crate::error::AppError::Forbidden(_)) => {
                            tracing::warn!(
                                "cloud-init Secret denied in namespace {namespace}; embedding userData inline"
                            );
                            Some(CloudInitAttachment::Inline {
                                user_data: ud,
                                network_data,
                            })
                        }
                        Err(e) => return Err(e),
                    }
                }
                Some(ud) => Some(CloudInitAttachment::Inline {
                    user_data: ud,
                    network_data,
                }),
            };
            (cloud_init, None)
        };

        // Build KubeVirt VM spec
        let kube_vm = self.build_kubevirt_vm(req, cloud_init, sysprep_secret)?;

        // Create in Kubernetes
        let created = virt::create_vm(client.clone(), &namespace, kube_vm)
            .await
            .map_err(|e| {
                if let Some(kube::Error::Api(resp)) = e.downcast_ref::<kube::Error>() {
                    if resp.code == 422 {
                        return AppError::ValidationError(format!(
                            "KubeVirt rejected VM spec: {}",
                            resp.message
                        ));
                    }
                }
                AppError::Internal(e.to_string())
            })?;

        let mut vm = self.convert_vm_with_vmi(client, created, &namespace).await;
        vm.generated_root_password = generated_root_password;
        Ok(vm)
    }

    /// Start a VM
    pub async fn start_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Starting VM: {}/{}", namespace, name);
        virt::start_vm(client, namespace, name).await?;
        Ok(())
    }

    /// Stop a VM
    pub async fn stop_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        force: bool,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Stopping VM: {}/{} (force: {})", namespace, name, force);
        if force {
            tracing::warn!("Force stop: deleting VMI for {}/{}", namespace, name);
            if let Err(e) = virt::delete_vmi(client.clone(), namespace, name).await {
                tracing::warn!("Failed to delete VMI during force stop: {}", e);
            }
        }
        // Set running=false on the VM spec to prevent automatic restart
        virt::stop_vm(client, namespace, name).await?;
        Ok(())
    }

    /// Restart a VM via the KubeVirt restart subresource API (atomic operation).
    pub async fn restart_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Restarting VM: {}/{}", namespace, name);
        virt::restart_vm(client, namespace, name).await?;
        Ok(())
    }

    /// Delete a VM
    pub async fn delete_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Deleting VM: {}/{}", namespace, name);
        virt::delete_vm(client.clone(), namespace, name).await?;

        let secret_name = cloud_init_secret_name(name);
        let secrets: Api<Secret> = Api::namespaced(client, namespace);
        match secrets.delete(&secret_name, &DeleteParams::default()).await {
            Ok(_) => {}
            Err(kube::Error::Api(e)) if e.code == 404 => {}
            Err(e) => tracing::warn!(
                "Failed to delete cloud-init secret {}/{}: {}",
                namespace,
                secret_name,
                e
            ),
        }
        Ok(())
    }

    /// Pause a VM via KubeVirt subresource API
    pub async fn pause_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Pausing VM: {}/{}", namespace, name);
        virt::pause_vm(client, namespace, name).await?;
        Ok(())
    }

    /// Resume a VM via KubeVirt subresource API
    pub async fn resume_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        info!("Resuming VM: {}/{}", namespace, name);
        virt::unpause_vm(client, namespace, name).await?;
        Ok(())
    }

    /// Create a snapshot of a VM
    pub async fn snapshot_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        snapshot_name: &str,
    ) -> Result<String> {
        let client = self.client(cluster_id).await?;
        info!(
            "Creating snapshot {} for VM: {}/{}",
            snapshot_name, namespace, name
        );

        // Create snapshot using VirtualMachineSnapshot CRD
        let snapshot = virt::create_snapshot(client, namespace, name, snapshot_name).await?;

        let snapshot_id = snapshot
            .metadata
            .name
            .unwrap_or_else(|| snapshot_name.to_string());
        info!("Snapshot created successfully: {}", snapshot_id);

        Ok(snapshot_id)
    }

    /// List snapshots for a VM (newest first by creation timestamp).
    pub async fn list_snapshots(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Vec<virt::VirtualMachineSnapshot>> {
        let client = self.client(cluster_id).await?;
        let mut snaps = virt::list_vm_snapshots(client, namespace, vm_name).await?;
        snaps.sort_by(|a, b| {
            let ta = a
                .metadata
                .creation_timestamp
                .as_ref()
                .map(|t| t.0.to_string())
                .unwrap_or_default();
            let tb = b
                .metadata
                .creation_timestamp
                .as_ref()
                .map(|t| t.0.to_string())
                .unwrap_or_default();
            tb.cmp(&ta)
        });
        Ok(snaps)
    }

    /// Delete a snapshot by name.
    pub async fn delete_snapshot(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        snapshot_name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        virt::delete_snapshot(client, namespace, snapshot_name).await?;
        Ok(())
    }

    /// Clone a VM
    pub async fn clone_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        new_name: &str,
    ) -> Result<VirtualMachine> {
        let client = self.client(cluster_id).await?;
        info!("Cloning VM: {}/{} to {}", namespace, name, new_name);

        // Get source VM
        let source_vm = virt::get_vm(client.clone(), namespace, name).await?;

        // Create new VM with modified name and clean metadata
        let mut cloned_vm = source_vm.clone();
        cloned_vm.metadata = kube::api::ObjectMeta {
            name: Some(new_name.to_string()),
            namespace: source_vm.metadata.namespace.clone(),
            labels: Some(std::collections::BTreeMap::from([
                ("app".to_string(), new_name.to_string()),
                ("kubevirt.io/domain".to_string(), new_name.to_string()),
                ("cloned-from".to_string(), name.to_string()),
            ])),
            ..Default::default()
        };
        cloned_vm.spec.running = Some(false);

        // Update template metadata labels if they exist
        if let Some(ref mut template_meta) = cloned_vm.spec.template.metadata {
            if let Some(ref mut labels) = template_meta.labels {
                labels.insert("kubevirt.io/domain".to_string(), new_name.to_string());
            }
        }

        let created = virt::create_vm(client.clone(), namespace, cloned_vm).await?;

        Ok(self.convert_vm_with_vmi(client, created, namespace).await)
    }

    // Helper methods

    fn configured_root_password(&self, req: &CreateVmRequest) -> Option<String> {
        effective_password(
            req.initial_root_password.as_deref(),
            self.vm_initial_password.as_deref(),
        )
    }

    async fn put_cloud_init_secret(
        &self,
        client: &Client,
        namespace: &str,
        secret_name: &str,
        vm_name: &str,
        userdata: &str,
        network_data: Option<&str>,
    ) -> Result<()> {
        let mut string_data = BTreeMap::from([("userdata".to_string(), userdata.to_string())]);
        if let Some(nd) = network_data {
            // Same Secret, a second key -- KubeVirt's `networkDataSecretRef` is independent of
            // `secretRef` but can point at the same object (verified against vendored KubeVirt
            // source: rendervolumes.go handles `UserDataSecretRef`/`NetworkDataSecretRef` via
            // fully separate code paths, each mounting its named secret and reading
            // `userdata`/`networkdata` respectively).
            string_data.insert("networkdata".to_string(), nd.to_string());
        }
        let secret = Secret {
            metadata: ObjectMeta {
                name: Some(secret_name.to_string()),
                namespace: Some(namespace.to_string()),
                labels: Some(BTreeMap::from([
                    ("managed-by".to_string(), "ragnarok".to_string()),
                    ("ragnarok.io/vm-cloudinit".to_string(), vm_name.to_string()),
                ])),
                ..Default::default()
            },
            string_data: Some(string_data),
            type_: Some("Opaque".to_string()),
            ..Default::default()
        };

        let api: Api<Secret> = Api::namespaced(client.clone(), namespace);
        match api.delete(secret_name, &DeleteParams::default()).await {
            Ok(_) => {}
            Err(kube::Error::Api(e)) if e.code == 404 => {}
            Err(e) => tracing::warn!("Pre-delete cloud-init secret {}: {}", secret_name, e),
        }
        api.create(&PostParams::default(), &secret)
            .await
            .map_err(|e| match &e {
                kube::Error::Api(resp) if resp.code == 403 => AppError::Forbidden(format!(
                    "cannot create cloud-init Secret {secret_name} in namespace {namespace}: {}",
                    resp.message
                )),
                _ => AppError::Internal(format!(
                    "Failed to create cloud-init Secret {secret_name}: {e}"
                )),
            })?;
        Ok(())
    }

    /// Windows sysprep secret -- unverified, see `compose_windows_unattend`'s doc comment.
    /// KubeVirt's sysprep volume mounts this Secret's data as a CD-ROM and requires the
    /// unattend file at exactly the key `autounattend.xml`.
    async fn put_sysprep_secret(
        &self,
        client: &Client,
        namespace: &str,
        secret_name: &str,
        vm_name: &str,
        unattend_xml: &str,
    ) -> Result<()> {
        let secret = Secret {
            metadata: ObjectMeta {
                name: Some(secret_name.to_string()),
                namespace: Some(namespace.to_string()),
                labels: Some(BTreeMap::from([
                    ("managed-by".to_string(), "ragnarok".to_string()),
                    ("ragnarok.io/vm-sysprep".to_string(), vm_name.to_string()),
                ])),
                ..Default::default()
            },
            string_data: Some(BTreeMap::from([(
                "autounattend.xml".to_string(),
                unattend_xml.to_string(),
            )])),
            type_: Some("Opaque".to_string()),
            ..Default::default()
        };

        let api: Api<Secret> = Api::namespaced(client.clone(), namespace);
        match api.delete(secret_name, &DeleteParams::default()).await {
            Ok(_) => {}
            Err(kube::Error::Api(e)) if e.code == 404 => {}
            Err(e) => tracing::warn!("Pre-delete sysprep secret {}: {}", secret_name, e),
        }
        api.create(&PostParams::default(), &secret)
            .await
            .map_err(|e| match &e {
                kube::Error::Api(resp) if resp.code == 403 => AppError::Forbidden(format!(
                    "cannot create sysprep Secret {secret_name} in namespace {namespace}: {}",
                    resp.message
                )),
                _ => AppError::Internal(format!(
                    "Failed to create sysprep Secret {secret_name}: {e}"
                )),
            })?;
        Ok(())
    }

    fn build_kubevirt_vm(
        &self,
        req: CreateVmRequest,
        cloud_init: Option<CloudInitAttachment>,
        sysprep_secret: Option<String>,
    ) -> Result<virt::VirtualMachine> {
        use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;

        // Build boot volume based on source_type
        let source_type = req.source_type.as_deref().unwrap_or("container_disk");
        let (boot_disk_name, boot_volume) = match source_type {
            "pvc" => {
                let pvc_name = req.pvc_name.as_deref().unwrap_or(&req.name);
                (
                    "rootdisk".to_string(),
                    virt::Volume::new(
                        "rootdisk".to_string(),
                        virt::VolumeSource::PersistentVolumeClaim(
                            virt::PersistentVolumeClaimSource {
                                claim_name: pvc_name.to_string(),
                            },
                        ),
                    ),
                )
            }
            "datavolume" => {
                let dv_name = req.datavolume_name.as_deref().unwrap_or(&req.name);
                (
                    "rootdisk".to_string(),
                    virt::Volume::new(
                        "rootdisk".to_string(),
                        virt::VolumeSource::DataVolume(virt::DataVolumeSource {
                            name: dv_name.to_string(),
                        }),
                    ),
                )
            }
            "url" => {
                // For URL import, reference a DataVolume that should be created separately
                let dv_name = format!("{}-dv", req.name);
                (
                    "rootdisk".to_string(),
                    virt::Volume::new(
                        "rootdisk".to_string(),
                        virt::VolumeSource::DataVolume(virt::DataVolumeSource { name: dv_name }),
                    ),
                )
            }
            _ => {
                // Default: container_disk
                (
                    "containerdisk".to_string(),
                    virt::Volume::new(
                        "containerdisk".to_string(),
                        virt::VolumeSource::ContainerDisk(virt::ContainerDisk {
                            image: req.image.clone(),
                        }),
                    ),
                )
            }
        };

        let mut volumes = vec![boot_volume];
        let mut disks = vec![virt::Disk {
            name: boot_disk_name,
            disk: virt::DiskTarget {
                bus: "virtio".to_string(),
            },
            serial: None,
        }];

        if let Some(ci) = cloud_init {
            let cloud_init_no_cloud = match ci {
                CloudInitAttachment::Inline {
                    user_data,
                    network_data,
                } => {
                    let mut m = serde_json::json!({ "userData": user_data });
                    if let Some(nd) = network_data {
                        m["networkData"] = serde_json::json!(nd);
                    }
                    m
                }
                CloudInitAttachment::Secret {
                    secret_name,
                    has_network_data,
                } => {
                    // KubeVirt's CloudInitNoCloudSource field for a Secret-backed userdata
                    // reference is `secretRef`, not `userDataSecretRef` (verified against the
                    // live cluster's VirtualMachine CRD schema) -- the wrong key name was
                    // silently dropped by the API server, producing an empty cloudInitNoCloud
                    // block and a KubeVirt admission rejection on every VM create that took
                    // this (default) code path.
                    let mut m = serde_json::json!({ "secretRef": { "name": secret_name } });
                    if has_network_data {
                        // Independent field from `secretRef`, even though it points at the
                        // same Secret object here (which already carries both `userdata` and
                        // `networkdata` keys, set together in `put_cloud_init_secret`).
                        m["networkDataSecretRef"] = serde_json::json!({ "name": secret_name });
                    }
                    m
                }
            };
            let ci_volume = virt::Volume {
                name: "cloudinitdisk".to_string(),
                container_disk: None,
                persistent_volume_claim: None,
                data_volume: None,
                cloud_init_no_cloud: Some(cloud_init_no_cloud),
                cloud_init_config_drive: None,
                empty_disk: None,
                sysprep: None,
            };
            volumes.push(ci_volume);
            disks.push(virt::Disk {
                name: "cloudinitdisk".to_string(),
                disk: virt::DiskTarget {
                    bus: "virtio".to_string(),
                },
                serial: None,
            });
        }

        // Windows first-boot provisioning (unverified -- see compose_windows_unattend).
        if let Some(secret_name) = sysprep_secret {
            volumes.push(virt::Volume {
                name: "sysprep".to_string(),
                container_disk: None,
                persistent_volume_claim: None,
                data_volume: None,
                cloud_init_no_cloud: None,
                cloud_init_config_drive: None,
                empty_disk: None,
                sysprep: Some(serde_json::json!({ "secret": { "name": secret_name } })),
            });
            disks.push(virt::Disk {
                name: "sysprep".to_string(),
                disk: virt::DiskTarget {
                    bus: "sata".to_string(),
                },
                serial: None,
            });
        }

        // QEMU guest agent virtio-serial channel — attached to every VM by default so the
        // FluxVM guest agent (installed via cloud-init below) and KubeVirt's own
        // AgentConnected condition both have a transport, regardless of source_type/cloud-init use.
        volumes.push(virt::Volume {
            name: "guestagent".to_string(),
            container_disk: None,
            persistent_volume_claim: None,
            data_volume: None,
            cloud_init_no_cloud: None,
            cloud_init_config_drive: None,
            empty_disk: Some(serde_json::json!({ "capacity": "1Mi" })),
            sysprep: None,
        });
        disks.push(virt::Disk {
            name: "guestagent".to_string(),
            disk: virt::DiskTarget {
                bus: "virtio".to_string(),
            },
            serial: Some("org.qemu.guest_agent.0".to_string()),
        });

        let mut labels = std::collections::BTreeMap::from([
            ("app".to_string(), req.name.clone()),
            ("managed-by".to_string(), "ragnarok".to_string()),
        ]);
        if let Some(extra) = &req.labels {
            if let Some(obj) = extra.as_object() {
                for (k, v) in obj {
                    if k.is_empty() || k.len() > 63 {
                        continue;
                    }
                    let s = match v {
                        serde_json::Value::String(s) => s.clone(),
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        _ => continue,
                    };
                    labels.insert(k.clone(), s);
                }
            }
        }

        let net_name = req
            .network
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("default");
        // Only the default masquerade interface can forward exposed ports (see
        // `virt::InterfacePort`'s doc comment) -- a bridge/Multus interface already has
        // full L2 access, so `exposure` is a no-op there.
        let exposure_ports: Option<Vec<virt::InterfacePort>> = req.exposure.as_ref().map(|exp| {
            exp.ports
                .iter()
                .map(|p| virt::InterfacePort {
                    name: Some(p.name.clone()),
                    port: p.target_port.unwrap_or(p.port),
                    protocol: p.protocol.clone(),
                })
                .collect()
        });
        let (networks, interfaces) = if net_name != "default" && net_name != "pod" {
            (
                vec![virt::NetworkSpec {
                    name: "default".to_string(),
                    pod: None,
                    multus: Some(virt::MultusNetwork {
                        network_name: net_name.to_string(),
                    }),
                }],
                vec![virt::Interface {
                    name: "default".to_string(),
                    masquerade: None,
                    bridge: Some(serde_json::json!({})),
                    ports: None,
                }],
            )
        } else {
            (
                vec![virt::NetworkSpec {
                    name: "default".to_string(),
                    pod: Some(serde_json::json!({})),
                    multus: None,
                }],
                vec![virt::Interface {
                    name: "default".to_string(),
                    masquerade: Some(serde_json::json!({})),
                    bridge: None,
                    ports: exposure_ports,
                }],
            )
        };

        let mut vm = virt::VirtualMachine {
            api_version: "kubevirt.io/v1".to_string(),
            kind: "VirtualMachine".to_string(),
            metadata: ObjectMeta {
                name: Some(req.name.clone()),
                namespace: None,
                labels: Some(labels),
                ..Default::default()
            },
            spec: virt::VirtualMachineSpec {
                running: req.auto_start,
                template: virt::VirtualMachineTemplate {
                    metadata: Some(ObjectMeta {
                        labels: Some(std::collections::BTreeMap::from([(
                            "kubevirt.io/domain".to_string(),
                            req.name.clone(),
                        )])),
                        ..Default::default()
                    }),
                    spec: virt::VirtualMachineInstanceSpec {
                        domain: virt::DomainSpec {
                            resources: virt::ResourceRequirements {
                                requests: virt::ResourceList {
                                    memory: req.memory.clone(),
                                    cpu: req.cpu.to_string(),
                                },
                                limits: Some(virt::ResourceList {
                                    memory: req.memory.clone(),
                                    cpu: req.cpu.to_string(),
                                }),
                            },
                            devices: virt::DevicesSpec {
                                disks: Some(disks),
                                interfaces: Some(interfaces),
                                tpm: None,
                            },
                            launch_security: None,
                            firmware: None,
                            features: None,
                        },
                        volumes: Some(volumes),
                        networks: Some(networks),
                        node_selector: None,
                    },
                },
            },
            status: None,
        };

        if let Some(ref conf) = req.confidential {
            crate::confidential::sovereign::enforce_region_lock(
                conf,
                &crate::confidential::sovereign::SovereignConfig::from_env(),
            )?;
            if crate::confidential::trust_enforcement::QuarantineStore::load(
                &crate::confidential::data_dir(),
            )
            .is_quarantined(&req.name)
            {
                return Err(crate::error::AppError::ValidationError(format!(
                    "VM '{}' is quarantined by trust enforcement",
                    req.name
                )));
            }
            if conf.enabled {
                let host_tee = crate::confidential::tee::TeeCapabilities {
                    host: crate::confidential::tee::probe_host_tee(),
                    clusters: vec![],
                    supported_runtime_classes: crate::confidential::tee::supported_runtime_classes(
                    ),
                };
                crate::confidential::policy::TrustPolicy::from_env()
                    .evaluate_vm_create(conf, &host_tee)?;
                let catalog = crate::confidential::image::ImageCatalog::load(
                    &crate::confidential::data_dir(),
                );
                crate::confidential::image::deploy_image_gate(conf, &catalog)?;
                crate::confidential::kubevirt::apply_confidential_vm(&mut vm, conf, &req.name);
                let att =
                    std::sync::Arc::new(crate::confidential::attestation::AttestationService::new(
                        crate::confidential::data_dir(),
                    ));
                let broker = crate::confidential::secrets::SecretBroker::new(
                    att,
                    &crate::confidential::data_dir(),
                );
                let _ = broker.register_vm(&req.name, conf);
            }
        }

        Ok(vm)
    }

    async fn convert_vm_with_vmi(
        &self,
        client: Client,
        kube_vm: virt::VirtualMachine,
        namespace: &str,
    ) -> VirtualMachine {
        let name = kube_vm.metadata.name.clone().unwrap_or_default();
        let ns = kube_vm
            .metadata
            .namespace
            .clone()
            .unwrap_or_else(|| namespace.to_string());

        // Determine status from VM spec
        let is_running = kube_vm.spec.running.unwrap_or(false);

        // Try to get VMI for additional runtime info
        let vmi = virt::get_vmi(client, &ns, &name).await.ok().flatten();

        let (status, ip_address, node) = if let Some(ref vmi) = vmi {
            let phase = vmi
                .status
                .as_ref()
                .and_then(|s| s.phase.as_ref())
                .map(|p| p.as_str());

            // Check if VM is paused via conditions
            let is_paused = vmi
                .status
                .as_ref()
                .and_then(|s| s.conditions.as_ref())
                .map(|conds| {
                    conds
                        .iter()
                        .any(|c| c.condition_type == "Paused" && c.status == "True")
                })
                .unwrap_or(false);

            let status = if is_paused {
                VmStatus::Paused
            } else {
                match phase {
                    Some("Running") => VmStatus::Running,
                    Some("Pending") | Some("Scheduling") => VmStatus::Starting,
                    Some("Failed") => VmStatus::Failed,
                    Some("Succeeded") => VmStatus::Stopped,
                    _ if is_running => VmStatus::Starting,
                    _ => VmStatus::Stopped,
                }
            };

            let ip = vmi
                .status
                .as_ref()
                .and_then(|s| s.interfaces.as_ref())
                .and_then(|ifaces| ifaces.first())
                .and_then(|iface| iface.ip_address.clone());

            let node = vmi.status.as_ref().and_then(|s| s.node_name.clone());

            (status, ip, node)
        } else if is_running {
            (VmStatus::Starting, None, None)
        } else {
            (VmStatus::Stopped, None, None)
        };

        let resources = &kube_vm.spec.template.spec.domain.resources;
        let cpu_str = if !resources.requests.cpu.is_empty() {
            &resources.requests.cpu
        } else if let Some(limits) = &resources.limits {
            &limits.cpu
        } else {
            "1"
        };
        let memory_str = if !resources.requests.memory.is_empty() {
            resources.requests.memory.clone()
        } else if let Some(limits) = &resources.limits {
            limits.memory.clone()
        } else {
            "1Gi".to_string()
        };

        // Calculate disk size from volumes
        let disk = self.calculate_disk_size(&kube_vm);

        // Lightweight state intelligence from VMI conditions (no extra API calls)
        let vmi_phase = vmi
            .as_ref()
            .and_then(|v| v.status.as_ref())
            .and_then(|s| s.phase.clone());
        let vmi_conditions: Option<Vec<(String, String)>> = vmi
            .as_ref()
            .and_then(|v| v.status.as_ref())
            .and_then(|s| s.conditions.as_ref())
            .map(|conds| {
                conds
                    .iter()
                    .map(|c| (c.condition_type.clone(), c.status.clone()))
                    .collect()
            });
        let state_intelligence = Some(StateIntelligenceService::analyze_lightweight(
            &status,
            vmi_phase.as_deref(),
            vmi_conditions.as_deref(),
        ));

        let confidential =
            crate::confidential::kubevirt::confidential_from_labels(&kube_vm.metadata);
        let attestation_state = confidential
            .as_ref()
            .map(|c| self.resolve_attestation_state(&name, c));

        VirtualMachine {
            id: name.clone(),
            name,
            namespace: ns,
            status,
            cpu: if cpu_str.ends_with('m') {
                // Millicore format: "500m" -> 1 (round up)
                let millis: u32 = cpu_str.trim_end_matches('m').parse().unwrap_or(1000);
                millis.div_ceil(1000)
            } else {
                cpu_str.parse().unwrap_or(1)
            },
            memory: memory_str,
            disk,
            ip_address,
            node,
            image: self.extract_image(&kube_vm),
            created_at: kube_vm
                .metadata
                .creation_timestamp
                .map(|ts| crate::kube::jiff_compat::jiff_to_chrono(&ts.0))
                .unwrap_or_else(chrono::Utc::now),
            updated_at: chrono::Utc::now(),
            state_intelligence,
            confidential,
            attestation_state,
            generated_root_password: None,
            warnings: None,
        }
    }

    fn resolve_attestation_state(
        &self,
        vm_name: &str,
        conf: &crate::confidential::ConfidentialVmSpec,
    ) -> crate::models::AttestationState {
        use crate::confidential::attestation::{AttestationService, AttestationVerdict};
        use crate::models::AttestationState;

        if !conf.enabled || !conf.attestation.required {
            return AttestationState::NotRequired;
        }
        let svc = AttestationService::new(crate::confidential::data_dir());
        if svc.passed(vm_name) {
            return AttestationState::Passed;
        }
        if let Some(st) = svc.status(vm_name) {
            return match st.last_verdict {
                AttestationVerdict::Fail => AttestationState::Failed,
                AttestationVerdict::Pending => AttestationState::Pending,
                AttestationVerdict::Pass => AttestationState::Passed,
            };
        }
        AttestationState::Pending
    }

    /// Submit guest attestation report and return updated VM view.
    pub async fn submit_attestation(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        report: crate::confidential::attestation::AttestationReport,
    ) -> Result<VirtualMachine> {
        use crate::confidential::attestation::AttestationService;

        let svc = AttestationService::new(crate::confidential::data_dir());
        svc.verify(&report)
            .map_err(|e| AppError::ValidationError(e.to_string()))?;
        self.get_vm(cluster_id, namespace, name).await
    }

    fn calculate_disk_size(&self, kube_vm: &virt::VirtualMachine) -> String {
        // Try to find PVC volume size from the VM spec
        let result = kube_vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .and_then(|volumes| {
                volumes.iter().find_map(|vol| {
                    if vol.persistent_volume_claim.is_some() {
                        Some("PVC".to_string())
                    } else {
                        vol.data_volume.as_ref().map(|dv| format!("DV:{}", dv.name))
                    }
                })
            })
            .unwrap_or_else(|| "unknown".to_string());
        result
    }

    fn extract_image(&self, kube_vm: &virt::VirtualMachine) -> String {
        let image = kube_vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .and_then(|vols| {
                vols.iter()
                    .find_map(|vol| vol.container_disk.as_ref().map(|cd| cd.image.clone()))
            })
            .unwrap_or_else(|| "unknown".to_string());
        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_req() -> CreateVmRequest {
        CreateVmRequest {
            name: "web-1".to_string(),
            namespace: None,
            cpu: 2,
            memory: "4Gi".to_string(),
            disk: "20Gi".to_string(),
            image: "quay.io/containerdisks/ubuntu:22.04".to_string(),
            network: None,
            auto_start: None,
            source_type: None,
            pvc_name: None,
            datavolume_name: None,
            source_url: None,
            ssh_keys: None,
            ssh_key_ids: None,
            initial_root_password: None,
            cloud_init_use_secret: None,
            template_id: None,
            labels: None,
            confidential: None,
            security_profile: None,
            runtime_pool_ref: None,
            custom_user_data: None,
            security_groups: None,
            exposure: None,
            static_network: None,
        }
    }

    // ── validate_create_request ──────────────────────────────────────────

    #[test]
    fn validate_create_request_accepts_a_well_formed_request() {
        assert!(validate_create_request(&base_req()).is_ok());
    }

    #[test]
    fn validate_create_request_rejects_empty_name() {
        let req = CreateVmRequest {
            name: String::new(),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_uppercase_name() {
        let req = CreateVmRequest {
            name: "Web-1".to_string(),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_name_over_63_chars() {
        let req = CreateVmRequest {
            name: "a".repeat(64),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_zero_cpu() {
        let req = CreateVmRequest {
            cpu: 0,
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_cpu_over_64() {
        let req = CreateVmRequest {
            cpu: 65,
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_malformed_memory() {
        let req = CreateVmRequest {
            memory: "4gigabytes".to_string(),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_malformed_disk() {
        let req = CreateVmRequest {
            disk: "lots".to_string(),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_empty_image() {
        let req = CreateVmRequest {
            image: String::new(),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_image_over_255_chars() {
        let req = CreateVmRequest {
            image: "a".repeat(256),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_rejects_root_password_with_colon() {
        let req = CreateVmRequest {
            initial_root_password: Some("pass:word".to_string()),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_err());
    }

    #[test]
    fn validate_create_request_ignores_whitespace_only_root_password() {
        let req = CreateVmRequest {
            initial_root_password: Some("   ".to_string()),
            ..base_req()
        };
        assert!(validate_create_request(&req).is_ok());
    }

    // ── effective_password ───────────────────────────────────────────────

    #[test]
    fn effective_password_prefers_request_over_server_default() {
        assert_eq!(
            effective_password(Some("req-pass"), Some("server-pass")),
            Some("req-pass".to_string())
        );
    }

    #[test]
    fn effective_password_falls_back_to_server_default() {
        assert_eq!(
            effective_password(None, Some("server-pass")),
            Some("server-pass".to_string())
        );
    }

    #[test]
    fn effective_password_trims_and_ignores_whitespace_only_request_value() {
        assert_eq!(
            effective_password(Some("   "), Some("server-pass")),
            Some("server-pass".to_string())
        );
        assert_eq!(
            effective_password(Some("  req-pass  "), None),
            Some("req-pass".to_string())
        );
    }

    #[test]
    fn effective_password_is_none_when_nothing_configured() {
        assert_eq!(effective_password(None, None), None);
    }

    // ── compose_cloud_init_user_data ─────────────────────────────────────

    const TEST_GUESTKIT_URL: &str = "http://ragnarok-backend.ragnarok.svc.cluster.local:5010";

    #[test]
    fn compose_cloud_init_installs_guest_agent_without_password_or_keys() {
        let userdata =
            compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
                .unwrap()
                .unwrap();
        assert!(userdata.starts_with("#cloud-config"));
        assert!(userdata.contains("qemu-guest-agent"));
        assert!(userdata.contains("zyvor-guest-agent.service"));
        assert!(userdata
            .contains("zeus_url = \"http://ragnarok-backend.ragnarok.svc.cluster.local:5010\""));
        assert!(userdata.contains("namespace = \"default\""));
        assert!(!userdata.contains("chpasswd:"));
        assert!(!userdata.contains("ssh_authorized_keys"));
    }

    // ── compose_cloud_init_network_config ────────────────────────────────

    #[test]
    fn network_config_none_when_no_static_network() {
        assert!(compose_cloud_init_network_config(None).unwrap().is_none());
    }

    #[test]
    fn network_config_renders_additive_address_keeping_dhcp() {
        let cfg = crate::models::StaticNetworkConfig {
            address: "203.0.113.5".to_string(),
            prefix_len: None,
            gateway: None,
            nameservers: None,
            interface: None,
        };
        let yaml = compose_cloud_init_network_config(Some(&cfg)).unwrap().unwrap();
        assert!(yaml.contains("dhcp4: true"));
        assert!(yaml.contains("203.0.113.5/32"));
        assert!(yaml.contains("eth0"));
        // Gateway/nameservers are reserved, not rendered, in this additive mode.
        assert!(!yaml.contains("routes:"));
        assert!(!yaml.contains("nameservers:"));
    }

    #[test]
    fn network_config_uses_custom_interface_and_prefix() {
        let cfg = crate::models::StaticNetworkConfig {
            address: "10.0.5.10".to_string(),
            prefix_len: Some(24),
            gateway: None,
            nameservers: None,
            interface: Some("eth1".to_string()),
        };
        let yaml = compose_cloud_init_network_config(Some(&cfg)).unwrap().unwrap();
        assert!(yaml.contains("eth1"));
        assert!(yaml.contains("10.0.5.10/24"));
    }

    #[test]
    fn network_config_rejects_invalid_address() {
        let cfg = crate::models::StaticNetworkConfig {
            address: "not-an-ip".to_string(),
            prefix_len: None,
            gateway: None,
            nameservers: None,
            interface: None,
        };
        assert!(compose_cloud_init_network_config(Some(&cfg)).is_err());
    }

    #[test]
    fn network_config_rejects_out_of_range_prefix() {
        let cfg = crate::models::StaticNetworkConfig {
            address: "10.0.0.5".to_string(),
            prefix_len: Some(64),
            gateway: None,
            nameservers: None,
            interface: None,
        };
        assert!(compose_cloud_init_network_config(Some(&cfg)).is_err());
    }

    #[test]
    fn network_config_rejects_invalid_gateway_and_nameserver() {
        let bad_gw = crate::models::StaticNetworkConfig {
            address: "10.0.0.5".to_string(),
            prefix_len: None,
            gateway: Some("not-an-ip".to_string()),
            nameservers: None,
            interface: None,
        };
        assert!(compose_cloud_init_network_config(Some(&bad_gw)).is_err());

        let bad_ns = crate::models::StaticNetworkConfig {
            address: "10.0.0.5".to_string(),
            prefix_len: None,
            gateway: None,
            nameservers: Some(vec!["not-an-ip".to_string()]),
            interface: None,
        };
        assert!(compose_cloud_init_network_config(Some(&bad_ns)).is_err());
    }

    // ── merge_cloud_init_custom_data ─────────────────────────────────────

    #[test]
    fn merge_cloud_init_unions_list_keys_with_required_last() {
        let required = compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        let custom = "#cloud-config\npackages:\n  - htop\nruncmd:\n  - echo custom-first\n";
        let merged = merge_cloud_init_custom_data(&required, custom).unwrap();

        assert!(merged.starts_with("#cloud-config"));
        assert!(merged.contains("htop"));
        assert!(merged.contains("qemu-guest-agent"));
        let runcmd_idx = merged.find("runcmd:").unwrap();
        let custom_idx = merged[runcmd_idx..].find("echo custom-first").unwrap();
        let agent_idx = merged[runcmd_idx..].find("zyvor-guest-agent").unwrap();
        assert!(
            custom_idx < agent_idx,
            "custom runcmd entries should precede the required agent-install ones"
        );
    }

    #[test]
    fn merge_cloud_init_passes_through_unrelated_keys() {
        let required = compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        let custom = "#cloud-config\ntimezone: UTC\n";
        let merged = merge_cloud_init_custom_data(&required, custom).unwrap();
        assert!(merged.contains("timezone: UTC"));
    }

    #[test]
    fn merge_cloud_init_rejects_managed_key_redefinition() {
        let required = compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        for custom in [
            "#cloud-config\nssh_authorized_keys:\n  - ssh-ed25519 AAA\n",
            "#cloud-config\ndisable_root: true\n",
            "#cloud-config\nssh_pwauth: false\n",
        ] {
            let err = merge_cloud_init_custom_data(&required, custom).unwrap_err();
            assert!(matches!(err, AppError::ValidationError(_)));
        }
    }

    #[test]
    fn merge_cloud_init_rejects_invalid_yaml() {
        let required = compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        let err = merge_cloud_init_custom_data(&required, "not: [valid: yaml").unwrap_err();
        assert!(matches!(err, AppError::ValidationError(_)));
    }

    #[test]
    fn merge_cloud_init_rejects_non_mapping_top_level() {
        let required = compose_cloud_init_user_data(&base_req(), None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        let err = merge_cloud_init_custom_data(&required, "- just\n- a\n- list\n").unwrap_err();
        assert!(matches!(err, AppError::ValidationError(_)));
    }

    #[test]
    fn compose_cloud_init_includes_bootstrap_token_when_configured() {
        let userdata = compose_cloud_init_user_data(
            &base_req(),
            None,
            "default",
            TEST_GUESTKIT_URL,
            Some("s3cr3t-token"),
        )
        .unwrap()
        .unwrap();
        assert!(userdata.contains("bootstrap_token = \"s3cr3t-token\""));
    }

    #[test]
    fn compose_cloud_init_includes_chpasswd_block_for_password() {
        let userdata = compose_cloud_init_user_data(
            &base_req(),
            Some("s3cret"),
            "default",
            TEST_GUESTKIT_URL,
            None,
        )
        .unwrap()
        .unwrap();
        assert!(userdata.starts_with("#cloud-config"));
        assert!(userdata.contains("chpasswd:"));
        assert!(userdata.contains("root:s3cret"));
        assert!(!userdata.contains("ssh_authorized_keys"));
    }

    #[test]
    fn compose_cloud_init_includes_ssh_keys_without_password() {
        let req = CreateVmRequest {
            ssh_keys: Some(vec!["ssh-ed25519 AAAAC3abc user@host".to_string()]),
            ..base_req()
        };
        let userdata = compose_cloud_init_user_data(&req, None, "default", TEST_GUESTKIT_URL, None)
            .unwrap()
            .unwrap();
        assert!(!userdata.contains("chpasswd:"));
        assert!(userdata.contains("ssh_authorized_keys:"));
        assert!(userdata.contains("ssh-ed25519 AAAAC3abc user@host"));
    }

    #[test]
    fn compose_cloud_init_rejects_malformed_ssh_key() {
        let req = CreateVmRequest {
            ssh_keys: Some(vec!["not-a-valid-key".to_string()]),
            ..base_req()
        };
        assert!(
            compose_cloud_init_user_data(&req, None, "default", TEST_GUESTKIT_URL, None).is_err()
        );
    }

    #[test]
    fn compose_cloud_init_combines_password_and_keys() {
        let req = CreateVmRequest {
            ssh_keys: Some(vec!["ssh-rsa AAAAB3abc user@host".to_string()]),
            ..base_req()
        };
        let userdata =
            compose_cloud_init_user_data(&req, Some("s3cret"), "default", TEST_GUESTKIT_URL, None)
                .unwrap()
                .unwrap();
        assert!(userdata.contains("chpasswd:"));
        assert!(userdata.contains("ssh_authorized_keys:"));
    }

    // ── Windows support (unverified against a real guest -- see compose_windows_unattend) ──

    #[test]
    fn is_windows_image_detects_common_windows_refs() {
        assert!(is_windows_image(
            "registry.example/windows-server-2022:latest"
        ));
        assert!(is_windows_image("Registry.Example/WINDOWS-10:latest"));
        assert!(is_windows_image("registry.example/win-server-2019:latest"));
        assert!(!is_windows_image("quay.io/containerdisks/fedora:latest"));
        assert!(!is_windows_image("quay.io/containerdisks/ubuntu:22.04"));
    }

    #[test]
    fn powershell_encoded_command_round_trips_utf16le() {
        use base64::Engine;
        let script = "Write-Output 'hello world'";
        let encoded = powershell_encoded_command(script);
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&encoded)
            .unwrap();
        let utf16: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let decoded = String::from_utf16(&utf16).unwrap();
        assert_eq!(decoded, script);
    }

    #[test]
    fn compose_windows_unattend_produces_well_formed_specialize_pass() {
        let xml = compose_windows_unattend(
            "ragnarok-vms",
            "win-test",
            "http://ragnarok-backend.ragnarok.svc.cluster.local:5010",
            Some("s3cr3t-token"),
        );
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(xml.contains("<unattend xmlns=\"urn:schemas-microsoft-com:unattend\">"));
        assert!(xml.contains("pass=\"specialize\""));
        assert!(xml.contains("Microsoft-Windows-Deployment"));
        assert!(xml.contains("powershell.exe -NoProfile -ExecutionPolicy Bypass -EncodedCommand "));
        // No raw script content should leak into the XML outside the encoded command --
        // everything sensitive/complex is base64, avoiding all XML-escaping risk.
        assert!(!xml.contains("guest-agent.toml"));
        assert!(!xml.contains("bootstrap_token"));
    }
}
