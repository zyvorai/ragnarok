use crate::error::{AppError, Result};
use crate::kube::{create_client, virt};
use crate::models::{CreateVmRequest, VirtualMachine, VmStatus};
use kube::Client;
use std::sync::OnceLock;
use tracing::{debug, info};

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

pub struct VmService {
    client: Client,
}

impl VmService {
    pub async fn new() -> Result<Self> {
        debug!("Initializing VmService");
        let client = create_client().await?;
        debug!("VmService initialized successfully");
        Ok(Self { client })
    }

    /// Access the underlying Kubernetes client for reuse.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List all VMs across all namespaces (or specific namespace)
    pub async fn list_vms(&self, namespace: Option<&str>) -> Result<Vec<VirtualMachine>> {
        let ns = namespace.unwrap_or("default");
        debug!("Querying KubeVirt VMs in namespace={}", ns);

        let kube_vms = virt::list_vms(self.client.clone(), ns).await?;
        debug!("Found {} KubeVirt VM resources, fetching VMI details...", kube_vms.len());

        // Fetch VMI details in parallel instead of sequentially (avoids N+1)
        let futures: Vec<_> = kube_vms
            .into_iter()
            .map(|kube_vm| self.convert_vm_with_vmi(kube_vm, ns))
            .collect();

        let vms = futures_util::future::join_all(futures).await;
        debug!("Resolved {} VMs with VMI details", vms.len());

        Ok(vms)
    }

    /// Get a specific VM by name
    pub async fn get_vm(&self, namespace: &str, name: &str) -> Result<VirtualMachine> {
        debug!("Fetching VM resource: {}/{}", namespace, name);

        let kube_vm = virt::get_vm(self.client.clone(), namespace, name).await?;
        debug!("Fetched VM {}/{}, resolving VMI...", namespace, name);

        Ok(self.convert_vm_with_vmi(kube_vm, namespace).await)
    }

    /// Create a new VM. Namespace must be provided (routes fill in config default).
    pub async fn create_vm(&self, req: CreateVmRequest, default_namespace: &str) -> Result<VirtualMachine> {
        let namespace = req
            .namespace
            .as_deref()
            .unwrap_or(default_namespace)
            .to_string();
        info!("Creating VM: {}/{}", namespace, req.name);

        // Validate request
        self.validate_create_request(&req)?;

        let vm_name = req.name.clone();

        // Build KubeVirt VM spec
        let kube_vm = self.build_kubevirt_vm(req)?;

        // Create in Kubernetes
        let created = virt::create_vm(self.client.clone(), &namespace, kube_vm).await?;
        debug!("VM created: {}/{}", namespace, vm_name);

        Ok(self.convert_vm_with_vmi(created, &namespace).await)
    }

    /// Start a VM
    pub async fn start_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Starting VM: {}/{}", namespace, name);
        debug!("Sending start request to KubeVirt for {}/{}", namespace, name);
        virt::start_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} start request completed", namespace, name);
        Ok(())
    }

    /// Stop a VM
    pub async fn stop_vm(&self, namespace: &str, name: &str, force: bool) -> Result<()> {
        info!("Stopping VM: {}/{} (force: {})", namespace, name, force);
        debug!("Sending stop request to KubeVirt for {}/{}", namespace, name);
        virt::stop_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} stop request completed", namespace, name);
        Ok(())
    }

    /// Restart a VM by setting running to false then true in a single update cycle.
    pub async fn restart_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Restarting VM: {}/{}", namespace, name);
        debug!("Phase 1: stopping VM {}/{}", namespace, name);
        virt::stop_vm(self.client.clone(), namespace, name).await?;
        debug!("Phase 2: starting VM {}/{}", namespace, name);
        virt::start_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} restart completed", namespace, name);
        Ok(())
    }

    /// Delete a VM
    pub async fn delete_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Deleting VM: {}/{}", namespace, name);
        debug!("Sending delete request to KubeVirt for {}/{}", namespace, name);
        virt::delete_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} deletion completed", namespace, name);
        Ok(())
    }

    /// Pause a VM via KubeVirt subresource API
    pub async fn pause_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Pausing VM: {}/{}", namespace, name);
        debug!("Sending pause request to KubeVirt subresource API for {}/{}", namespace, name);
        virt::pause_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} pause completed", namespace, name);
        Ok(())
    }

    /// Resume a VM via KubeVirt subresource API
    pub async fn resume_vm(&self, namespace: &str, name: &str) -> Result<()> {
        info!("Resuming VM: {}/{}", namespace, name);
        debug!("Sending unpause request to KubeVirt subresource API for {}/{}", namespace, name);
        virt::unpause_vm(self.client.clone(), namespace, name).await?;
        debug!("VM {}/{} resume completed", namespace, name);
        Ok(())
    }

    /// Create a snapshot of a VM
    pub async fn snapshot_vm(
        &self,
        namespace: &str,
        name: &str,
        snapshot_name: &str,
    ) -> Result<String> {
        info!(
            "Creating snapshot {} for VM: {}/{}",
            snapshot_name, namespace, name
        );

        // Create snapshot using VirtualMachineSnapshot CRD
        debug!("Sending snapshot create request to KubeVirt for {}/{}", namespace, name);
        let snapshot =
            virt::create_snapshot(self.client.clone(), namespace, name, snapshot_name).await?;

        let snapshot_id = snapshot
            .metadata
            .name
            .unwrap_or_else(|| snapshot_name.to_string());
        info!("Snapshot created successfully: {}", snapshot_id);
        debug!("Snapshot {} ready for VM {}/{}", snapshot_id, namespace, name);

        Ok(snapshot_id)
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
        debug!("Fetching source VM {}/{} for clone", namespace, name);
        let source_vm = virt::get_vm(self.client.clone(), namespace, name).await?;
        debug!("Source VM fetched: cpu={} memory={}", source_vm.spec.template.spec.domain.resources.requests.cpu, source_vm.spec.template.spec.domain.resources.requests.memory);

        // Create new VM with modified name
        let mut cloned_vm = source_vm.clone();
        if let Some(metadata) = &mut cloned_vm.metadata.name {
            *metadata = new_name.to_string();
        }
        cloned_vm.metadata.uid = None;
        cloned_vm.metadata.resource_version = None;
        cloned_vm.spec.running = Some(false);
        debug!("Cloned VM spec prepared: name={} running=false", new_name);

        let created = virt::create_vm(self.client.clone(), namespace, cloned_vm).await?;
        debug!("Clone of {}/{} created as {}", namespace, name, new_name);

        Ok(self.convert_vm_with_vmi(created, namespace).await)
    }

    // Helper methods

    fn validate_create_request(&self, req: &CreateVmRequest) -> Result<()> {
        debug!("Validating VM create request: name='{}' cpu={} memory='{}' disk='{}' image='{}' namespace={:?} auto_start={:?}", req.name, req.cpu, req.memory, req.disk, req.image, req.namespace, req.auto_start);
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

        debug!("VM create request validated: {}", req.name);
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
                                limits: None,
                            },
                            devices: virt::DevicesSpec {
                                disks: Some(vec![virt::Disk {
                                    name: "containerdisk".to_string(),
                                    disk: virt::DiskTarget {
                                        bus: "virtio".to_string(),
                                    },
                                }]),
                                interfaces: Some(vec![virt::Interface {
                                    name: "default".to_string(),
                                    masquerade: Some(serde_json::json!({})),
                                }]),
                            },
                        },
                        volumes: Some(vec![virt::Volume::new(
                            "containerdisk".to_string(),
                            virt::VolumeSource::ContainerDisk(virt::ContainerDisk {
                                image: req.image.clone(),
                            }),
                        )]),
                        networks: Some(vec![virt::NetworkSpec {
                            name: "default".to_string(),
                            pod: Some(serde_json::json!({})),
                        }]),
                    },
                },
            },
            status: None,
        };

        Ok(vm)
    }

    async fn convert_vm_with_vmi(
        &self,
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
        let vmi = virt::get_vmi(self.client.clone(), &ns, &name)
            .await
            .ok()
            .flatten();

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
                    conds.iter().any(|c| c.condition_type == "Paused" && c.status == "True")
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

        tracing::debug!("Converting VM {}/{}: status={:?} ip={:?} node={:?}", ns, name, status, ip_address, node);

        VirtualMachine {
            id: name.clone(),
            name,
            namespace: ns,
            status,
            cpu: cpu_str.parse().unwrap_or(1),
            memory: memory_str,
            disk,
            ip_address,
            node,
            image: self.extract_image(&kube_vm),
            created_at: kube_vm
                .metadata
                .creation_timestamp
                .map(|ts| ts.0)
                .unwrap_or_else(chrono::Utc::now),
            updated_at: chrono::Utc::now(),
        }
    }

    fn calculate_disk_size(&self, kube_vm: &virt::VirtualMachine) -> String {
        let vm_name = kube_vm.metadata.name.as_deref().unwrap_or("unknown");
        debug!("Calculating disk size for VM '{}'", vm_name);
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
                    } else { vol.data_volume.as_ref().map(|dv| format!("DV:{}", dv.name)) }
                })
            })
            .unwrap_or_else(|| "20Gi".to_string());
        debug!("Disk size for VM '{}': {}", vm_name, result);
        result
    }

    fn extract_image(&self, kube_vm: &virt::VirtualMachine) -> String {
        let vm_name = kube_vm.metadata.name.as_deref().unwrap_or("unknown");
        let image = kube_vm
            .spec
            .template
            .spec
            .volumes
            .as_ref()
            .and_then(|vols| vols.iter().find_map(|vol| {
                vol.container_disk.as_ref().map(|cd| cd.image.clone())
            }))
            .unwrap_or_else(|| "unknown".to_string());
        debug!("Extracted image for VM '{}': {}", vm_name, image);
        image
    }
}
