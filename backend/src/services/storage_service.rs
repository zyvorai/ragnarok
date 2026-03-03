use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::Volume;
use k8s_openapi::api::core::v1::PersistentVolumeClaim;
use kube::api::{ListParams, PostParams};
use kube::{Api, Client};
use tracing::{debug, info};

pub struct StorageService {
    client: Client,
}

impl StorageService {
    pub async fn new() -> Result<Self> {
        debug!("Initializing StorageService");
        let client = crate::kube::create_client().await?;
        info!("StorageService initialized successfully");
        Ok(Self { client })
    }

    /// List all PersistentVolumeClaims (storage volumes) in a namespace
    pub async fn list_volumes(&self, namespace: Option<&str>) -> Result<Vec<Volume>> {
        let ns = namespace.unwrap_or("default");
        debug!("Listing storage volumes in namespace: {}", ns);

        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(self.client.clone(), ns);
        let lp = ListParams::default();
        let pvc_list = pvcs.list(&lp).await?;
        debug!("K8s API returned {} PVCs in namespace={}", pvc_list.items.len(), ns);

        let volumes: Vec<Volume> = pvc_list
            .items
            .into_iter()
            .map(|pvc| {
                let name = pvc.metadata.name.clone().unwrap_or_default();
                let size = pvc
                    .spec
                    .as_ref()
                    .and_then(|spec| spec.resources.as_ref())
                    .and_then(|res| res.requests.as_ref())
                    .and_then(|req| req.get("storage"))
                    .map(|q| q.0.clone())
                    .unwrap_or_else(|| "unknown".to_string());

                let storage_class = pvc
                    .spec
                    .as_ref()
                    .and_then(|spec| spec.storage_class_name.clone())
                    .unwrap_or_else(|| "default".to_string());

                let attached_to = pvc.status.as_ref().and_then(|status| {
                    if status.phase.as_deref() == Some("Bound") {
                        Some("in-use".to_string())
                    } else {
                        None
                    }
                });

                Volume {
                    name,
                    namespace: ns.to_string(),
                    size,
                    storage_class,
                    attached_to,
                }
            })
            .collect();

        debug!("Found {} PVCs", volumes.len());
        Ok(volumes)
    }

    /// Attach a volume (PVC) to a VM by updating the VM spec
    pub async fn attach_volume(
        &self,
        namespace: &str,
        vm_name: &str,
        volume_name: &str,
        _mount_path: Option<&str>,
    ) -> Result<()> {
        info!(
            "Attaching volume {} to VM {}/{}",
            volume_name, namespace, vm_name
        );

        // Verify PVC exists
        debug!("Verifying PVC '{}' exists in namespace={}", volume_name, namespace);
        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(self.client.clone(), namespace);
        pvcs.get(volume_name).await?;
        debug!("PVC '{}' verified in namespace={}", volume_name, namespace);

        // Get current VM spec
        debug!("Fetching current VM spec for volume attach: {}/{}", namespace, vm_name);
        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;
        debug!("VM spec fetched, current volumes={:?} disks={:?}",
            vm.spec.template.spec.volumes.as_ref().map(|v| v.len()),
            vm.spec.template.spec.domain.devices.disks.as_ref().map(|d| d.len())
        );

        // Check if volume is already attached
        let volumes = vm.spec.template.spec.volumes.get_or_insert_with(Vec::new);
        if volumes.iter().any(|v| v.name == volume_name) {
            tracing::warn!("Volume '{}' already attached to VM {}/{}", volume_name, namespace, vm_name);
            return Err(AppError::ValidationError(format!(
                "Volume '{}' is already attached to VM",
                volume_name
            )));
        }

        // Add PVC volume reference
        volumes.push(virt::Volume::new(
            volume_name.to_string(),
            virt::VolumeSource::PersistentVolumeClaim(
                virt::PersistentVolumeClaimSource {
                    claim_name: volume_name.to_string(),
                },
            ),
        ));

        // Add disk device
        let disks = vm
            .spec
            .template
            .spec
            .domain
            .devices
            .disks
            .get_or_insert_with(Vec::new);
        disks.push(virt::Disk {
            name: volume_name.to_string(),
            disk: virt::DiskTarget {
                bus: "virtio".to_string(),
            },
        });
        debug!("Added PVC volume and virtio disk for '{}'", volume_name);

        // Apply updated VM spec
        debug!("Applying updated VM spec with volume attachment for {}/{}", namespace, vm_name);
        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
        api.replace(vm_name, &PostParams::default(), &vm).await?;

        info!(
            "Volume {} attached to VM {}/{} successfully",
            volume_name, namespace, vm_name
        );

        Ok(())
    }

    /// Detach a volume from a VM by updating the VM spec
    pub async fn detach_volume(
        &self,
        namespace: &str,
        vm_name: &str,
        volume_name: &str,
    ) -> Result<()> {
        info!(
            "Detaching volume {} from VM {}/{}",
            volume_name, namespace, vm_name
        );

        debug!("Fetching current VM spec for volume detach: {}/{}", namespace, vm_name);
        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        // Remove volume reference
        if let Some(volumes) = &mut vm.spec.template.spec.volumes {
            let before = volumes.len();
            volumes.retain(|v| v.name != volume_name);
            debug!("Removed volume '{}' from spec: {} -> {} entries", volume_name, before, volumes.len());
        }

        // Remove disk device
        if let Some(disks) = &mut vm.spec.template.spec.domain.devices.disks {
            let before = disks.len();
            disks.retain(|d| d.name != volume_name);
            debug!("Removed disk '{}' from devices: {} -> {} entries", volume_name, before, disks.len());
        }

        debug!("Applying updated VM spec for volume detach: {}/{}", namespace, vm_name);
        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
        api.replace(vm_name, &PostParams::default(), &vm).await?;

        info!(
            "Volume {} detached from VM {}/{} successfully",
            volume_name, namespace, vm_name
        );

        Ok(())
    }

    /// Create a new PersistentVolumeClaim
    pub async fn create_volume(
        &self,
        namespace: &str,
        name: &str,
        size: &str,
        storage_class: &str,
    ) -> Result<Volume> {
        info!(
            "Creating volume {}/{} (size: {}, class: {})",
            namespace, name, size, storage_class
        );

        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(self.client.clone(), namespace);

        let pvc = serde_json::from_value(serde_json::json!({
            "apiVersion": "v1",
            "kind": "PersistentVolumeClaim",
            "metadata": {
                "name": name,
                "namespace": namespace,
                "labels": {
                    "managed-by": "kubevm-studio"
                }
            },
            "spec": {
                "accessModes": ["ReadWriteOnce"],
                "resources": {
                    "requests": {
                        "storage": size
                    }
                },
                "storageClassName": storage_class
            }
        }))?;

        pvcs.create(&PostParams::default(), &pvc).await?;
        debug!("PVC {} created in namespace={}", name, namespace);

        Ok(Volume {
            name: name.to_string(),
            namespace: namespace.to_string(),
            size: size.to_string(),
            storage_class: storage_class.to_string(),
            attached_to: None,
        })
    }
}
