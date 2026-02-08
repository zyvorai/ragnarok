use crate::error::{AppError, Result};
use crate::kube::{create_client, virt};
use crate::models::{CreateVmRequest, VirtualMachine, VmStatus};
use kube::Client;
use tracing::{info, warn};

pub struct VmService {
    client: Client,
}

impl VmService {
    pub async fn new() -> Result<Self> {
        let client = create_client().await?;
        Ok(Self { client })
    }

    /// List all VMs across all namespaces (or specific namespace)
    pub async fn list_vms(&self, namespace: Option<&str>) -> Result<Vec<VirtualMachine>> {
        let ns = namespace.unwrap_or("default");
        info!("Listing VMs in namespace: {}", ns);

        let kube_vms = virt::list_vms(self.client.clone(), ns).await?;

        let vms = kube_vms
            .into_iter()
            .map(|kube_vm| self.convert_vm(kube_vm))
            .collect();

        Ok(vms)
    }

    /// Get a specific VM by name
    pub async fn get_vm(&self, namespace: &str, name: &str) -> Result<VirtualMachine> {
        info!("Getting VM: {}/{}", namespace, name);

        let kube_vm = virt::get_vm(self.client.clone(), namespace, name).await?;

        Ok(self.convert_vm(kube_vm))
    }

    /// Create a new VM
    pub async fn create_vm(&self, req: CreateVmRequest) -> Result<VirtualMachine> {
        let namespace = req.namespace.clone().unwrap_or_else(|| "default".to_string());
        info!("Creating VM: {}/{}", namespace, req.name);

        // Validate request
        self.validate_create_request(&req)?;

        // Build KubeVirt VM spec
        let kube_vm = self.build_kubevirt_vm(req)?;

        // Create in Kubernetes
        let created = virt::create_vm(self.client.clone(), &namespace, kube_vm).await?;

        Ok(self.convert_vm(created))
    }

    /// Start a VM
    pub async fn start_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Starting VM: {}/{}", namespace, name);
        virt::start_vm(self.client.clone(), namespace, name).await?;
        Ok(())
    }

    /// Stop a VM
    pub async fn stop_vm(&self, namespace: &str, name: &str, force: bool) -> Result<()> {
        info!("Stopping VM: {}/{} (force: {})", namespace, name, force);
        virt::stop_vm(self.client.clone(), namespace, name).await?;
        Ok(())
    }

    /// Restart a VM
    pub async fn restart_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Restarting VM: {}/{}", namespace, name);
        self.stop_vm(namespace, name, false).await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        self.start_vm(namespace, name).await?;
        Ok(())
    }

    /// Delete a VM
    pub async fn delete_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Deleting VM: {}/{}", namespace, name);
        virt::delete_vm(self.client.clone(), namespace, name).await?;
        Ok(())
    }

    /// Pause a VM
    pub async fn pause_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Pausing VM: {}/{}", namespace, name);
        // TODO: Implement actual pause via virtctl
        warn!("Pause VM not yet implemented");
        Err(AppError::VirtError("Pause not yet implemented".to_string()))
    }

    /// Resume a VM
    pub async fn resume_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Resuming VM: {}/{}", namespace, name);
        // TODO: Implement actual resume via virtctl
        warn!("Resume VM not yet implemented");
        Err(AppError::VirtError("Resume not yet implemented".to_string()))
    }

    /// Create a snapshot of a VM
    pub async fn snapshot_vm(
        &self,
        namespace: &str,
        name: &str,
        snapshot_name: &str,
    ) -> Result<String> {
        info!("Creating snapshot {} for VM: {}/{}", snapshot_name, namespace, name);
        // TODO: Implement snapshot using VirtualMachineSnapshot CRD
        warn!("Snapshot not yet implemented");
        Err(AppError::VirtError("Snapshot not yet implemented".to_string()))
    }

    /// Clone a VM
    pub async fn clone_vm(
        &self,
        namespace: &str,
        name: &str,
        new_name: &str,
    ) -> Result<VirtualMachine> {
        info!("Cloning VM: {}/{} to {}", namespace, name, new_name);

        // Get source VM
        let source_vm = virt::get_vm(self.client.clone(), namespace, name).await?;

        // Create new VM with modified name
        let mut cloned_vm = source_vm.clone();
        if let Some(metadata) = &mut cloned_vm.metadata.name {
            *metadata = new_name.to_string();
        }
        cloned_vm.metadata.uid = None;
        cloned_vm.metadata.resource_version = None;
        cloned_vm.spec.running = Some(false);

        let created = virt::create_vm(self.client.clone(), namespace, cloned_vm).await?;

        Ok(self.convert_vm(created))
    }

    // Helper methods

    fn validate_create_request(&self, req: &CreateVmRequest) -> Result<()> {
        if req.name.is_empty() {
            return Err(AppError::ValidationError("VM name cannot be empty".to_string()));
        }

        if req.cpu == 0 {
            return Err(AppError::ValidationError("CPU must be at least 1".to_string()));
        }

        if req.memory.is_empty() {
            return Err(AppError::ValidationError("Memory cannot be empty".to_string()));
        }

        Ok(())
    }

    fn build_kubevirt_vm(&self, req: CreateVmRequest) -> Result<virt::VirtualMachine> {
        use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;

        let vm = virt::VirtualMachine {
            metadata: ObjectMeta {
                name: Some(req.name.clone()),
                namespace: req.namespace.clone(),
                labels: Some(std::collections::BTreeMap::from([
                    ("app".to_string(), req.name.clone()),
                    ("managed-by".to_string(), "kubevm-studio".to_string()),
                ])),
                ..Default::default()
            },
            spec: virt::VirtualMachineSpec {
                running: req.auto_start,
                template: virt::VirtualMachineTemplate {
                    metadata: Some(ObjectMeta {
                        labels: Some(std::collections::BTreeMap::from([
                            ("kubevirt.io/domain".to_string(), req.name.clone()),
                        ])),
                        ..Default::default()
                    }),
                    spec: virt::VirtualMachineInstanceSpec {
                        domain: virt::DomainSpec {
                            resources: virt::ResourceRequirements {
                                requests: virt::ResourceList {
                                    memory: req.memory.clone(),
                                    cpu: req.cpu.to_string(),
                                },
                            },
                            devices: virt::DevicesSpec {
                                disks: Some(vec![
                                    virt::Disk {
                                        name: "containerdisk".to_string(),
                                        disk: virt::DiskTarget {
                                            bus: "virtio".to_string(),
                                        },
                                    },
                                ]),
                                interfaces: Some(vec![
                                    virt::Interface {
                                        name: "default".to_string(),
                                        masquerade: Some(serde_json::json!({})),
                                    },
                                ]),
                            },
                        },
                        volumes: Some(vec![
                            virt::Volume {
                                name: "containerdisk".to_string(),
                                source: virt::VolumeSource::ContainerDisk(virt::ContainerDisk {
                                    image: req.image.clone(),
                                }),
                            },
                        ]),
                        networks: Some(vec![
                            virt::NetworkSpec {
                                name: "default".to_string(),
                                pod: Some(serde_json::json!({})),
                            },
                        ]),
                    },
                },
            },
            status: None,
        };

        Ok(vm)
    }

    fn convert_vm(&self, kube_vm: virt::VirtualMachine) -> VirtualMachine {
        let name = kube_vm.metadata.name.clone().unwrap_or_default();
        let namespace = kube_vm.metadata.namespace.clone().unwrap_or_else(|| "default".to_string());

        let status = if kube_vm.spec.running.unwrap_or(false) {
            VmStatus::Running
        } else {
            VmStatus::Stopped
        };

        let resources = &kube_vm.spec.template.spec.domain.resources.requests;

        VirtualMachine {
            id: name.clone(),
            name,
            namespace,
            status,
            cpu: resources.cpu.parse().unwrap_or(1),
            memory: resources.memory.clone(),
            disk: "20Gi".to_string(), // TODO: Parse from volumes
            ip_address: None, // TODO: Get from VMI status
            node: None, // TODO: Get from VMI status
            image: self.extract_image(&kube_vm),
            created_at: kube_vm.metadata.creation_timestamp
                .map(|ts| ts.0)
                .unwrap_or_else(chrono::Utc::now),
            updated_at: chrono::Utc::now(),
        }
    }

    fn extract_image(&self, kube_vm: &virt::VirtualMachine) -> String {
        kube_vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .and_then(|vols| vols.first())
            .and_then(|vol| match &vol.source {
                virt::VolumeSource::ContainerDisk(cd) => Some(cd.image.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "unknown".to_string())
    }
}
