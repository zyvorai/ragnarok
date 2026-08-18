// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::Volume;
use crate::services::cluster_manager::ClusterManager;
use k8s_openapi::api::core::v1::PersistentVolumeClaim;
use kube::api::PostParams;
use kube::{Api, Client};
use tracing::info;

pub struct StorageService {
    clusters: Arc<ClusterManager>,
}

impl StorageService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self { clusters }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    /// List PVCs in the given namespace scope.
    pub async fn list_volumes(
        &self,
        cluster_id: Option<&str>,
        scope: crate::namespace_scope::NamespaceScope,
    ) -> Result<Vec<Volume>> {
        let client = self.client(cluster_id).await?;
        let pvcs = crate::kube::scoped_list::list_pvcs(client, &scope).await?;

        let volumes: Vec<Volume> = pvcs
            .into_iter()
            .map(|pvc| {
                let ns = pvc
                    .metadata
                    .namespace
                    .clone()
                    .unwrap_or_else(|| "default".to_string());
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
                    namespace: ns,
                    size,
                    storage_class,
                    attached_to,
                }
            })
            .collect();

        Ok(volumes)
    }

    /// Attach a volume (PVC) to a VM by updating the VM spec
    pub async fn attach_volume(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        volume_name: &str,
        _mount_path: Option<&str>,
    ) -> Result<()> {
        info!(
            "Attaching volume {} to VM {}/{}",
            volume_name, namespace, vm_name
        );

        let client = self.client(cluster_id).await?;

        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), namespace);
        pvcs.get(volume_name).await?;

        let mut vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

        let volumes = vm.spec.template.spec.volumes.get_or_insert_with(Vec::new);
        if volumes.iter().any(|v| v.name == volume_name) {
            tracing::warn!(
                "Volume '{}' already attached to VM {}/{}",
                volume_name,
                namespace,
                vm_name
            );
            return Err(AppError::ValidationError(format!(
                "Volume '{}' is already attached to VM",
                volume_name
            )));
        }

        volumes.push(virt::Volume::new(
            volume_name.to_string(),
            virt::VolumeSource::PersistentVolumeClaim(virt::PersistentVolumeClaimSource {
                claim_name: volume_name.to_string(),
            }),
        ));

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
            serial: None,
        });

        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        api.replace(vm_name, &PostParams::default(), &vm)
            .await
            .map_err(|e| {
                if let kube::Error::Api(ref ae) = e {
                    if ae.code == 409 {
                        return AppError::Conflict(
                            "VM was modified concurrently. Please retry the operation.".to_string(),
                        );
                    }
                }
                e.into()
            })?;

        info!(
            "Volume {} attached to VM {}/{} successfully",
            volume_name, namespace, vm_name
        );

        Ok(())
    }

    /// Detach a volume from a VM by updating the VM spec
    pub async fn detach_volume(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        volume_name: &str,
    ) -> Result<()> {
        info!(
            "Detaching volume {} from VM {}/{}",
            volume_name, namespace, vm_name
        );

        let client = self.client(cluster_id).await?;
        let mut vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

        if let Some(volumes) = &mut vm.spec.template.spec.volumes {
            volumes.retain(|v| v.name != volume_name);
        }

        if let Some(disks) = &mut vm.spec.template.spec.domain.devices.disks {
            disks.retain(|d| d.name != volume_name);
        }

        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        api.replace(vm_name, &PostParams::default(), &vm)
            .await
            .map_err(|e| {
                if let kube::Error::Api(ref ae) = e {
                    if ae.code == 409 {
                        return AppError::Conflict(
                            "VM was modified concurrently. Please retry the operation.".to_string(),
                        );
                    }
                }
                e.into()
            })?;

        info!(
            "Volume {} detached from VM {}/{} successfully",
            volume_name, namespace, vm_name
        );

        Ok(())
    }

    /// Create a new PersistentVolumeClaim
    pub async fn create_volume(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
        size: &str,
        storage_class: &str,
    ) -> Result<Volume> {
        info!(
            "Creating volume {}/{} (size: {}, class: {})",
            namespace, name, size, storage_class
        );

        let client = self.client(cluster_id).await?;
        let pvcs: Api<PersistentVolumeClaim> = Api::namespaced(client, namespace);

        let pvc = serde_json::from_value(serde_json::json!({
            "apiVersion": "v1",
            "kind": "PersistentVolumeClaim",
            "metadata": {
                "name": name,
                "namespace": namespace,
                "labels": {
                    "managed-by": "ragnarok"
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
