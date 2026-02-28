use crate::error::Result;
use crate::models::Volume;
use kube::{Client, Api};
use kube::api::{ListParams, PostParams};
use k8s_openapi::api::core::v1::PersistentVolumeClaim;
use tracing::info;

pub struct StorageService {
    client: Client,
}

impl StorageService {
    pub async fn new() -> Result<Self> {
        let client = crate::kube::create_client().await?;
        Ok(Self { client })
    }

    /// List all PersistentVolumeClaims (storage volumes) in a namespace
    pub async fn list_volumes(&self, namespace: Option<&str>) -> Result<Vec<Volume>> {
        let ns = namespace.unwrap_or("default");
        info!("Listing storage volumes in namespace: {}", ns);

        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(self.client.clone(), ns);
        let lp = ListParams::default();

        let pvc_list = pvcs.list(&lp).await?;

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

                // Check if volume is bound (attached)
                let attached_to = pvc
                    .status
                    .as_ref()
                    .and_then(|status| {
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

        Ok(volumes)
    }

    /// Attach a volume (PVC) to a VM
    pub async fn attach_volume(
        &self,
        namespace: &str,
        vm_name: &str,
        volume_name: &str,
        mount_path: Option<&str>,
    ) -> Result<()> {
        info!(
            "Attaching volume {} to VM {}/{} (mount_path: {:?})",
            volume_name, namespace, vm_name, mount_path
        );

        // Verify the PVC exists
        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(self.client.clone(), namespace);
        let _pvc = pvcs.get(volume_name).await?;

        // Verify the VM exists
        let _vm = crate::kube::virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        // In a real implementation, this would:
        // 1. Get the VirtualMachine CRD
        // 2. Update spec.template.spec.volumes to add PersistentVolumeClaim reference
        // 3. Update spec.template.spec.domain.devices.disks to add disk device
        // 4. Apply the updated VM spec
        // 5. If VM is running, may require restart

        info!("Volume attachment would require VM spec update and potential restart");

        Ok(())
    }

    /// Detach a volume from a VM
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

        // Similar to attach, this would require VM spec modification
        let _vm = crate::kube::virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        info!("Volume detachment would require VM spec update and potential restart");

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

        Ok(Volume {
            name: name.to_string(),
            namespace: namespace.to_string(),
            size: size.to_string(),
            storage_class: storage_class.to_string(),
            attached_to: None,
        })
    }
}
