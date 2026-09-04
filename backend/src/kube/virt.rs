// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use anyhow::Result;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, ListParams, PostParams};
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

fn validate_k8s_name(name: &str, field: &str) -> std::result::Result<(), crate::error::AppError> {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re =
        RE.get_or_init(|| regex::Regex::new(r"^[a-z0-9]([a-z0-9\-]{0,61}[a-z0-9])?$").unwrap());
    if !re.is_match(name) {
        return Err(crate::error::AppError::ValidationError(format!(
            "{} '{}' must be lowercase alphanumeric with hyphens, 1-63 chars",
            field, name
        )));
    }
    Ok(())
}

/// KubeVirt VirtualMachine CRD representation
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachine {
    #[serde(default = "VirtualMachine::api_version_default")]
    pub api_version: String,
    #[serde(default = "VirtualMachine::kind_default")]
    pub kind: String,
    pub metadata: ObjectMeta,
    pub spec: VirtualMachineSpec,
    pub status: Option<VirtualMachineStatus>,
}

impl VirtualMachine {
    fn api_version_default() -> String {
        "kubevirt.io/v1".to_string()
    }
    fn kind_default() -> String {
        "VirtualMachine".to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineSpec {
    pub running: Option<bool>,
    pub template: VirtualMachineTemplate,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineTemplate {
    pub metadata: Option<ObjectMeta>,
    pub spec: VirtualMachineInstanceSpec,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineInstanceSpec {
    pub domain: DomainSpec,
    pub volumes: Option<Vec<Volume>>,
    pub networks: Option<Vec<NetworkSpec>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_selector: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DomainSpec {
    #[serde(default)]
    pub resources: ResourceRequirements,
    #[serde(default)]
    pub devices: DevicesSpec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_security: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firmware: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ResourceRequirements {
    #[serde(default)]
    pub requests: ResourceList,
    #[serde(default)]
    pub limits: Option<ResourceList>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ResourceList {
    #[serde(default)]
    pub memory: String,
    #[serde(default)]
    pub cpu: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DevicesSpec {
    pub disks: Option<Vec<Disk>>,
    pub interfaces: Option<Vec<Interface>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tpm: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Disk {
    pub name: String,
    pub disk: DiskTarget,
    /// virtio-serial channel name (e.g. `org.qemu.guest_agent.0`) for the QEMU guest agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiskTarget {
    pub bus: String,
}

/// A single forwarded port on a masquerade-bound interface. KubeVirt's masquerade binding
/// only NATs *outbound* guest traffic by default -- *inbound* traffic (e.g. from a NodePort
/// or LoadBalancer Service targeting the VM's pod) is only forwarded into the guest for
/// ports explicitly listed here. No ranges: each port is a discrete entry (see
/// `services::exposure_service` for why VM port exposure is a curated list, not a range).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterfacePort {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub port: u16,
    pub protocol: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Interface {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub masquerade: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<InterfacePort>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_disk: Option<ContainerDisk>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_volume_claim: Option<PersistentVolumeClaimSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_volume: Option<DataVolumeSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_init_no_cloud: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_init_config_drive: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty_disk: Option<serde_json::Value>,
    /// Windows first-boot provisioning (mounted as a CD-ROM containing `autounattend.xml`),
    /// the Windows analogue of `cloud_init_no_cloud`. Unverified -- see `vm_service.rs`'s
    /// `compose_windows_unattend` for why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sysprep: Option<serde_json::Value>,
}

/// Helper enum for creating volumes with typed sources
#[derive(Clone, Debug)]
pub enum VolumeSource {
    ContainerDisk(ContainerDisk),
    PersistentVolumeClaim(PersistentVolumeClaimSource),
    DataVolume(DataVolumeSource),
}

impl Volume {
    pub fn new(name: String, source: VolumeSource) -> Self {
        let mut vol = Volume {
            name,
            container_disk: None,
            persistent_volume_claim: None,
            data_volume: None,
            cloud_init_no_cloud: None,
            cloud_init_config_drive: None,
            empty_disk: None,
            sysprep: None,
        };
        match source {
            VolumeSource::ContainerDisk(cd) => vol.container_disk = Some(cd),
            VolumeSource::PersistentVolumeClaim(pvc) => vol.persistent_volume_claim = Some(pvc),
            VolumeSource::DataVolume(dv) => vol.data_volume = Some(dv),
        }
        vol
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerDisk {
    pub image: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentVolumeClaimSource {
    pub claim_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataVolumeSource {
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultusNetwork {
    pub network_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkSpec {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multus: Option<MultusNetwork>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineStatus {
    pub ready: Option<bool>,
    pub created: Option<bool>,
    pub conditions: Option<Vec<Condition>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Condition {
    #[serde(rename = "type")]
    pub type_: String,
    pub status: String,
}

impl k8s_openapi::Resource for VirtualMachine {
    const GROUP: &'static str = "kubevirt.io";
    const KIND: &'static str = "VirtualMachine";
    const VERSION: &'static str = "v1";
    const API_VERSION: &'static str = "kubevirt.io/v1";
    const URL_PATH_SEGMENT: &'static str = "virtualmachines";
    type Scope = k8s_openapi::NamespaceResourceScope;
}

impl k8s_openapi::Metadata for VirtualMachine {
    type Ty = ObjectMeta;

    fn metadata(&self) -> &Self::Ty {
        &self.metadata
    }

    fn metadata_mut(&mut self) -> &mut Self::Ty {
        &mut self.metadata
    }
}

/// List all VirtualMachines in a namespace
pub async fn list_vms(client: Client, namespace: &str) -> Result<Vec<VirtualMachine>> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let lp = ListParams::default();
    let vms = api.list(&lp).await?;
    Ok(vms.items)
}

/// List VirtualMachines across all namespaces (requires cluster-scoped list RBAC).
pub async fn list_vms_all(client: Client) -> Result<Vec<VirtualMachine>> {
    let api: Api<VirtualMachine> = Api::all(client);
    let vms = api.list(&ListParams::default()).await?;
    Ok(vms.items)
}

/// Get a specific VirtualMachine
pub async fn get_vm(
    client: Client,
    namespace: &str,
    name: &str,
) -> crate::error::Result<VirtualMachine> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    match api.get(name).await {
        Ok(vm) => Ok(vm),
        Err(kube::Error::Api(ae)) if ae.code == 404 => Err(crate::error::AppError::NotFound(
            format!("VM '{}' not found in namespace '{}'", name, namespace),
        )),
        Err(e) => Err(e.into()),
    }
}

/// Create a VirtualMachine
pub async fn create_vm(
    client: Client,
    namespace: &str,
    vm: VirtualMachine,
) -> Result<VirtualMachine> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let pp = PostParams::default();
    let created = api.create(&pp, &vm).await?;
    Ok(created)
}

/// Delete a VirtualMachine
pub async fn delete_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let dp = DeleteParams::default();
    api.delete(name, &dp).await?;
    Ok(())
}

/// Start a VirtualMachine
pub async fn start_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let mut vm = api.get(name).await?;
    vm.spec.running = Some(true);
    api.replace(name, &PostParams::default(), &vm).await?;
    Ok(())
}

/// Stop a VirtualMachine
pub async fn stop_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let mut vm = api.get(name).await?;
    vm.spec.running = Some(false);
    api.replace(name, &PostParams::default(), &vm).await?;
    Ok(())
}

/// Force-delete a VirtualMachineInstance (immediate termination)
pub async fn delete_vmi(client: Client, namespace: &str, name: &str) -> Result<()> {
    validate_k8s_name(namespace, "Namespace")?;
    validate_k8s_name(name, "VM name")?;
    let api: Api<VirtualMachineInstance> = Api::namespaced(client, namespace);
    match api.delete(name, &DeleteParams::default()).await {
        Ok(_) => Ok(()),
        Err(kube::Error::Api(ae)) if ae.code == 404 => {
            // VMI already gone — not an error for force stop
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

/// VirtualMachineInstance (VMI) - the actual running instance of a VM
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineInstance {
    #[serde(default)]
    pub api_version: String,
    #[serde(default)]
    pub kind: String,
    pub metadata: ObjectMeta,
    pub spec: VirtualMachineInstanceSpec,
    pub status: Option<VmiStatus>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmiStatus {
    pub phase: Option<String>,
    pub interfaces: Option<Vec<VmiInterface>>,
    pub node_name: Option<String>,
    pub conditions: Option<Vec<VmiCondition>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmiCondition {
    #[serde(rename = "type")]
    pub condition_type: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmiInterface {
    pub ip_address: Option<String>,
    pub name: String,
}

impl k8s_openapi::Resource for VirtualMachineInstance {
    const GROUP: &'static str = "kubevirt.io";
    const KIND: &'static str = "VirtualMachineInstance";
    const VERSION: &'static str = "v1";
    const API_VERSION: &'static str = "kubevirt.io/v1";
    const URL_PATH_SEGMENT: &'static str = "virtualmachineinstances";
    type Scope = k8s_openapi::NamespaceResourceScope;
}

impl k8s_openapi::Metadata for VirtualMachineInstance {
    type Ty = ObjectMeta;

    fn metadata(&self) -> &Self::Ty {
        &self.metadata
    }

    fn metadata_mut(&mut self) -> &mut Self::Ty {
        &mut self.metadata
    }
}

/// Get VirtualMachineInstance for a VM
pub async fn get_vmi(
    client: Client,
    namespace: &str,
    name: &str,
) -> Result<Option<VirtualMachineInstance>> {
    let api: Api<VirtualMachineInstance> = Api::namespaced(client, namespace);
    match api.get(name).await {
        Ok(vmi) => Ok(Some(vmi)),
        Err(kube::Error::Api(ae)) if ae.code == 404 => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// VirtualMachineSnapshot CRD
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineSnapshot {
    #[serde(default = "VirtualMachineSnapshot::api_version_default")]
    pub api_version: String,
    #[serde(default = "VirtualMachineSnapshot::kind_default")]
    pub kind: String,
    pub metadata: ObjectMeta,
    pub spec: VmSnapshotSpec,
    pub status: Option<VmSnapshotStatus>,
}

impl VirtualMachineSnapshot {
    fn api_version_default() -> String {
        "snapshot.kubevirt.io/v1alpha1".to_string()
    }
    fn kind_default() -> String {
        "VirtualMachineSnapshot".to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmSnapshotSpec {
    pub source: VmSnapshotSource,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmSnapshotSource {
    pub api_group: Option<String>,
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmSnapshotStatus {
    pub ready_to_use: Option<bool>,
    pub creation_time: Option<String>,
}

impl k8s_openapi::Resource for VirtualMachineSnapshot {
    const GROUP: &'static str = "snapshot.kubevirt.io";
    const KIND: &'static str = "VirtualMachineSnapshot";
    const VERSION: &'static str = "v1alpha1";
    const API_VERSION: &'static str = "snapshot.kubevirt.io/v1alpha1";
    const URL_PATH_SEGMENT: &'static str = "virtualmachinesnapshots";
    type Scope = k8s_openapi::NamespaceResourceScope;
}

impl k8s_openapi::Metadata for VirtualMachineSnapshot {
    type Ty = ObjectMeta;

    fn metadata(&self) -> &Self::Ty {
        &self.metadata
    }

    fn metadata_mut(&mut self) -> &mut Self::Ty {
        &mut self.metadata
    }
}

/// Create a snapshot of a VirtualMachine
pub async fn create_snapshot(
    client: Client,
    namespace: &str,
    vm_name: &str,
    snapshot_name: &str,
) -> Result<VirtualMachineSnapshot> {
    let api: Api<VirtualMachineSnapshot> = Api::namespaced(client, namespace);

    let snapshot = VirtualMachineSnapshot {
        api_version: "snapshot.kubevirt.io/v1alpha1".to_string(),
        kind: "VirtualMachineSnapshot".to_string(),
        metadata: ObjectMeta {
            name: Some(snapshot_name.to_string()),
            namespace: Some(namespace.to_string()),
            ..Default::default()
        },
        spec: VmSnapshotSpec {
            source: VmSnapshotSource {
                api_group: Some("kubevirt.io".to_string()),
                kind: "VirtualMachine".to_string(),
                name: vm_name.to_string(),
            },
        },
        status: None,
    };

    let pp = PostParams::default();
    let created = api.create(&pp, &snapshot).await?;
    Ok(created)
}

/// List VirtualMachineSnapshots for a given VM (by spec.source.name).
pub async fn list_vm_snapshots(
    client: Client,
    namespace: &str,
    vm_name: &str,
) -> Result<Vec<VirtualMachineSnapshot>> {
    let api: Api<VirtualMachineSnapshot> = Api::namespaced(client, namespace);
    let list = api.list(&ListParams::default()).await?;
    Ok(list
        .into_iter()
        .filter(|s| s.spec.source.name == vm_name)
        .collect())
}

/// Delete a VirtualMachineSnapshot by name.
pub async fn delete_snapshot(client: Client, namespace: &str, snapshot_name: &str) -> Result<()> {
    validate_k8s_name(snapshot_name, "Snapshot name")?;
    let api: Api<VirtualMachineSnapshot> = Api::namespaced(client, namespace);
    api.delete(snapshot_name, &DeleteParams::default()).await?;
    Ok(())
}

// ─── VirtualMachineRestore CRD ──────────────────────────────────────────────

/// VirtualMachineRestore CRD for restoring from snapshots
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineRestore {
    #[serde(default = "VirtualMachineRestore::api_version_default")]
    pub api_version: String,
    #[serde(default = "VirtualMachineRestore::kind_default")]
    pub kind: String,
    pub metadata: ObjectMeta,
    pub spec: VmRestoreSpec,
    pub status: Option<serde_json::Value>,
}

impl VirtualMachineRestore {
    fn api_version_default() -> String {
        "snapshot.kubevirt.io/v1alpha1".to_string()
    }
    fn kind_default() -> String {
        "VirtualMachineRestore".to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmRestoreSpec {
    pub target: VmRestoreTarget,
    pub virtual_machine_snapshot_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmRestoreTarget {
    pub api_group: String,
    pub kind: String,
    pub name: String,
}

impl k8s_openapi::Resource for VirtualMachineRestore {
    const GROUP: &'static str = "snapshot.kubevirt.io";
    const KIND: &'static str = "VirtualMachineRestore";
    const VERSION: &'static str = "v1alpha1";
    const API_VERSION: &'static str = "snapshot.kubevirt.io/v1alpha1";
    const URL_PATH_SEGMENT: &'static str = "virtualmachinerestores";
    type Scope = k8s_openapi::NamespaceResourceScope;
}

impl k8s_openapi::Metadata for VirtualMachineRestore {
    type Ty = ObjectMeta;

    fn metadata(&self) -> &Self::Ty {
        &self.metadata
    }

    fn metadata_mut(&mut self) -> &mut Self::Ty {
        &mut self.metadata
    }
}

/// Create a VirtualMachineRestore to restore a VM from a snapshot
pub async fn create_restore(
    client: Client,
    namespace: &str,
    vm_name: &str,
    snapshot_name: &str,
) -> Result<VirtualMachineRestore> {
    let api: Api<VirtualMachineRestore> = Api::namespaced(client, namespace);

    let restore = VirtualMachineRestore {
        api_version: "snapshot.kubevirt.io/v1alpha1".to_string(),
        kind: "VirtualMachineRestore".to_string(),
        metadata: ObjectMeta {
            generate_name: Some(format!("{}-restore-", vm_name)),
            namespace: Some(namespace.to_string()),
            ..Default::default()
        },
        spec: VmRestoreSpec {
            target: VmRestoreTarget {
                api_group: "kubevirt.io".to_string(),
                kind: "VirtualMachine".to_string(),
                name: vm_name.to_string(),
            },
            virtual_machine_snapshot_name: snapshot_name.to_string(),
        },
        status: None,
    };

    let pp = PostParams::default();
    let created = api.create(&pp, &restore).await?;
    Ok(created)
}

/// Restart a VirtualMachine via KubeVirt subresource API (atomic restart)
pub async fn restart_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    validate_k8s_name(namespace, "Namespace")?;
    validate_k8s_name(name, "VM name")?;
    let url = format!(
        "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachines/{}/restart",
        namespace, name
    );
    let request = http::Request::put(&url)
        .body("{}".as_bytes().to_vec())
        .map_err(|e| anyhow::anyhow!("Failed to build restart request: {}", e))?;
    client
        .request_text(request)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to restart VM: {}", e))?;
    Ok(())
}

/// Pause a running VirtualMachineInstance via KubeVirt subresource API
pub async fn pause_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    validate_k8s_name(namespace, "Namespace")?;
    validate_k8s_name(name, "VM name")?;
    let url = format!(
        "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachineinstances/{}/pause",
        namespace, name
    );
    let request = http::Request::put(&url)
        .body("{}".as_bytes().to_vec())
        .map_err(|e| anyhow::anyhow!("Failed to build pause request: {}", e))?;
    client
        .request_text(request)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to pause VM: {}", e))?;
    Ok(())
}

/// Unpause a paused VirtualMachineInstance via KubeVirt subresource API
pub async fn unpause_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    validate_k8s_name(namespace, "Namespace")?;
    validate_k8s_name(name, "VM name")?;
    let url = format!(
        "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachineinstances/{}/unpause",
        namespace, name
    );
    let request = http::Request::put(&url)
        .body("{}".as_bytes().to_vec())
        .map_err(|e| anyhow::anyhow!("Failed to build unpause request: {}", e))?;
    client
        .request_text(request)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to unpause VM: {}", e))?;
    Ok(())
}

// ─── VirtualMachineInstanceMigration CRD ────────────────────────────────────

/// VirtualMachineInstanceMigration CRD for live migration tracking
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineInstanceMigration {
    #[serde(default = "VirtualMachineInstanceMigration::api_version_default")]
    pub api_version: String,
    #[serde(default = "VirtualMachineInstanceMigration::kind_default")]
    pub kind: String,
    pub metadata: ObjectMeta,
    pub spec: VmiMigrationSpec,
    #[serde(default)]
    pub status: Option<VmiMigrationStatus>,
}

impl VirtualMachineInstanceMigration {
    fn api_version_default() -> String {
        "kubevirt.io/v1".to_string()
    }
    fn kind_default() -> String {
        "VirtualMachineInstanceMigration".to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmiMigrationSpec {
    pub vmi_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VmiMigrationStatus {
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub migration_state: Option<MigrationState>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationState {
    #[serde(default)]
    pub start_timestamp: Option<String>,
    #[serde(default)]
    pub end_timestamp: Option<String>,
    #[serde(default)]
    pub target_node: Option<String>,
    #[serde(default)]
    pub source_node: Option<String>,
    #[serde(default)]
    pub target_pod: Option<String>,
    #[serde(default)]
    pub target_node_address: Option<String>,
    #[serde(default)]
    pub completed: Option<bool>,
    #[serde(default)]
    pub failed: Option<bool>,
    #[serde(default)]
    pub abort_requested: Option<bool>,
    #[serde(default)]
    pub migration_uid: Option<String>,
}

impl k8s_openapi::Resource for VirtualMachineInstanceMigration {
    const GROUP: &'static str = "kubevirt.io";
    const KIND: &'static str = "VirtualMachineInstanceMigration";
    const VERSION: &'static str = "v1";
    const API_VERSION: &'static str = "kubevirt.io/v1";
    const URL_PATH_SEGMENT: &'static str = "virtualmachineinstancemigrations";
    type Scope = k8s_openapi::NamespaceResourceScope;
}

impl k8s_openapi::Metadata for VirtualMachineInstanceMigration {
    type Ty = ObjectMeta;

    fn metadata(&self) -> &Self::Ty {
        &self.metadata
    }

    fn metadata_mut(&mut self) -> &mut Self::Ty {
        &mut self.metadata
    }
}

/// List all VirtualMachineInstanceMigrations in a namespace
pub async fn list_migrations(
    client: Client,
    namespace: &str,
) -> Result<Vec<VirtualMachineInstanceMigration>> {
    let api: Api<VirtualMachineInstanceMigration> = Api::namespaced(client, namespace);
    let lp = ListParams::default();
    let migrations = api.list(&lp).await?;
    Ok(migrations.items)
}

/// List VirtualMachineInstanceMigrations across all namespaces.
pub async fn list_migrations_all(client: Client) -> Result<Vec<VirtualMachineInstanceMigration>> {
    let api: Api<VirtualMachineInstanceMigration> = Api::all(client);
    let migrations = api.list(&ListParams::default()).await?;
    Ok(migrations.items)
}

/// List VirtualMachineInstances in a namespace.
pub async fn list_vmis(client: Client, namespace: &str) -> Result<Vec<VirtualMachineInstance>> {
    let api: Api<VirtualMachineInstance> = Api::namespaced(client, namespace);
    let list = api.list(&ListParams::default()).await?;
    Ok(list.items)
}

/// List VirtualMachineInstances across all namespaces.
pub async fn list_vmis_all(client: Client) -> Result<Vec<VirtualMachineInstance>> {
    let api: Api<VirtualMachineInstance> = Api::all(client);
    let list = api.list(&ListParams::default()).await?;
    Ok(list.items)
}

/// Get a specific VirtualMachineInstanceMigration
pub async fn get_migration(
    client: Client,
    namespace: &str,
    name: &str,
) -> Result<VirtualMachineInstanceMigration> {
    let api: Api<VirtualMachineInstanceMigration> = Api::namespaced(client, namespace);
    Ok(api.get(name).await?)
}

/// Create a VirtualMachineInstanceMigration to trigger live migration
pub async fn create_migration(
    client: Client,
    namespace: &str,
    vmi_name: &str,
) -> Result<VirtualMachineInstanceMigration> {
    let api: Api<VirtualMachineInstanceMigration> = Api::namespaced(client, namespace);
    let migration = VirtualMachineInstanceMigration {
        api_version: "kubevirt.io/v1".to_string(),
        kind: "VirtualMachineInstanceMigration".to_string(),
        metadata: ObjectMeta {
            generate_name: Some(format!("{}-migration-", vmi_name)),
            namespace: Some(namespace.to_string()),
            ..Default::default()
        },
        spec: VmiMigrationSpec {
            vmi_name: vmi_name.to_string(),
        },
        status: None,
    };
    let pp = PostParams::default();
    let created = api.create(&pp, &migration).await?;
    Ok(created)
}

/// Delete (cancel) a VirtualMachineInstanceMigration
pub async fn cancel_migration(client: Client, namespace: &str, name: &str) -> Result<()> {
    let api: Api<VirtualMachineInstanceMigration> = Api::namespaced(client, namespace);
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}
