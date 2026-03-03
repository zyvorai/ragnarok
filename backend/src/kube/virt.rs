use anyhow::Result;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, ListParams, PostParams};
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

/// KubeVirt VirtualMachine CRD representation
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachine {
    pub metadata: ObjectMeta,
    pub spec: VirtualMachineSpec,
    pub status: Option<VirtualMachineStatus>,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineInstanceSpec {
    pub domain: DomainSpec,
    pub volumes: Option<Vec<Volume>>,
    pub networks: Option<Vec<NetworkSpec>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainSpec {
    #[serde(default)]
    pub resources: ResourceRequirements,
    #[serde(default)]
    pub devices: DevicesSpec,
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
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Disk {
    pub name: String,
    pub disk: DiskTarget,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiskTarget {
    pub bus: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Interface {
    pub name: String,
    pub masquerade: Option<serde_json::Value>,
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
pub struct NetworkSpec {
    pub name: String,
    pub pod: Option<serde_json::Value>,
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
    tracing::debug!("K8s API: listing VirtualMachines in namespace={}", namespace);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let lp = ListParams::default();
    let vms = api.list(&lp).await?;
    tracing::debug!("K8s API: found {} VirtualMachines", vms.items.len());
    Ok(vms.items)
}

/// Get a specific VirtualMachine
pub async fn get_vm(client: Client, namespace: &str, name: &str) -> Result<VirtualMachine> {
    tracing::debug!("K8s API: get VirtualMachine {}/{}", namespace, name);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let vm = api.get(name).await?;
    tracing::debug!("K8s API: got VM {}/{} running={:?}", namespace, name, vm.spec.running);
    Ok(vm)
}

/// Create a VirtualMachine
pub async fn create_vm(
    client: Client,
    namespace: &str,
    vm: VirtualMachine,
) -> Result<VirtualMachine> {
    let vm_name = vm.metadata.name.as_deref().unwrap_or("unknown");
    tracing::debug!("K8s API: creating VirtualMachine {}/{}", namespace, vm_name);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let pp = PostParams::default();
    let created = api.create(&pp, &vm).await?;
    tracing::debug!("K8s API: created VirtualMachine {}/{}", namespace, vm_name);
    Ok(created)
}

/// Delete a VirtualMachine
pub async fn delete_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    tracing::debug!("K8s API: deleting VirtualMachine {}/{}", namespace, name);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let dp = DeleteParams::default();
    api.delete(name, &dp).await?;
    tracing::debug!("K8s API: deleted VirtualMachine {}/{}", namespace, name);
    Ok(())
}

/// Start a VirtualMachine
pub async fn start_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    tracing::debug!("K8s API: starting VM {}/{} (setting running=true)", namespace, name);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let mut vm = api.get(name).await?;
    vm.spec.running = Some(true);
    api.replace(name, &PostParams::default(), &vm).await?;
    tracing::debug!("K8s API: VM {}/{} start requested", namespace, name);
    Ok(())
}

/// Stop a VirtualMachine
pub async fn stop_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    tracing::debug!("K8s API: stopping VM {}/{} (setting running=false)", namespace, name);
    let api: Api<VirtualMachine> = Api::namespaced(client, namespace);
    let mut vm = api.get(name).await?;
    vm.spec.running = Some(false);
    api.replace(name, &PostParams::default(), &vm).await?;
    tracing::debug!("K8s API: VM {}/{} stop requested", namespace, name);
    Ok(())
}

/// VirtualMachineInstance (VMI) - the actual running instance of a VM
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineInstance {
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
    tracing::debug!("K8s API: get VMI {}/{}", namespace, name);
    let api: Api<VirtualMachineInstance> = Api::namespaced(client, namespace);
    match api.get(name).await {
        Ok(vmi) => {
            let phase = vmi.status.as_ref().and_then(|s| s.phase.as_deref()).unwrap_or("unknown");
            tracing::debug!("K8s API: VMI {}/{} phase={}", namespace, name, phase);
            Ok(Some(vmi))
        }
        Err(kube::Error::Api(ae)) if ae.code == 404 => {
            tracing::debug!("K8s API: VMI {}/{} not found (VM not running)", namespace, name);
            Ok(None)
        }
        Err(e) => Err(e.into()),
    }
}

/// VirtualMachineSnapshot CRD
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VirtualMachineSnapshot {
    pub metadata: ObjectMeta,
    pub spec: VmSnapshotSpec,
    pub status: Option<VmSnapshotStatus>,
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
    tracing::debug!("K8s API: creating snapshot {} for VM {}/{}", snapshot_name, namespace, vm_name);
    let api: Api<VirtualMachineSnapshot> = Api::namespaced(client, namespace);

    let snapshot = VirtualMachineSnapshot {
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
    tracing::debug!("K8s API: snapshot {} created for VM {}/{}", snapshot_name, namespace, vm_name);
    Ok(created)
}

/// Pause a running VirtualMachineInstance via KubeVirt subresource API
pub async fn pause_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    tracing::debug!("K8s API: pausing VMI {}/{} via subresource", namespace, name);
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
    tracing::debug!("K8s API: VMI {}/{} paused", namespace, name);
    Ok(())
}

/// Unpause a paused VirtualMachineInstance via KubeVirt subresource API
pub async fn unpause_vm(client: Client, namespace: &str, name: &str) -> Result<()> {
    tracing::debug!("K8s API: unpausing VMI {}/{} via subresource", namespace, name);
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
    tracing::debug!("K8s API: VMI {}/{} unpaused", namespace, name);
    Ok(())
}
