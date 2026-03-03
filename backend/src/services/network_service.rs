use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::{Network, NetworkType};
use kube::api::PostParams;
use kube::{Api, Client};
use tracing::{debug, info};

pub struct NetworkService {
    client: Client,
}

impl NetworkService {
    pub async fn new() -> Result<Self> {
        debug!("Initializing NetworkService");
        let client = crate::kube::create_client().await?;
        info!("NetworkService initialized successfully");
        Ok(Self { client })
    }

    /// List available networks in a namespace
    /// Returns the default pod network plus any detected NetworkAttachmentDefinitions
    pub async fn list_networks(&self, namespace: Option<&str>) -> Result<Vec<Network>> {
        let ns = namespace.unwrap_or("default");
        debug!("Listing networks in namespace: {}", ns);

        let mut networks = vec![Network {
            name: "pod-network".to_string(),
            namespace: ns.to_string(),
            network_type: NetworkType::Default,
            cidr: Some("10.244.0.0/16".to_string()),
            vlan_id: None,
        }];

        // Try to list NetworkAttachmentDefinitions from Multus
        match self.list_net_attach_defs(ns).await {
            Ok(nad_networks) => networks.extend(nad_networks),
            Err(_) => {
                debug!("Multus NADs not available, using default Cilium network");
                // Multus/NADs not available, add default Cilium network
                networks.push(Network {
                    name: "cilium-network".to_string(),
                    namespace: ns.to_string(),
                    network_type: NetworkType::Cilium,
                    cidr: Some("10.0.0.0/16".to_string()),
                    vlan_id: None,
                });
            }
        }

        debug!("Found {} networks (including defaults)", networks.len());
        Ok(networks)
    }

    /// Try to list NetworkAttachmentDefinition CRDs (Multus)
    async fn list_net_attach_defs(&self, namespace: &str) -> anyhow::Result<Vec<Network>> {
        debug!("Querying NetworkAttachmentDefinitions in namespace={}", namespace);
        // NetworkAttachmentDefinition is a CRD from Multus
        let url = format!(
            "/apis/k8s.cni.cncf.io/v1/namespaces/{}/network-attachment-definitions",
            namespace
        );
        let request = http::Request::get(&url)
            .body(vec![])
            .map_err(|e| anyhow::anyhow!("Failed to build NAD request: {}", e))?;

        let response: serde_json::Value = self
            .client
            .request(request)
            .await
            .map_err(|e| anyhow::anyhow!("NADs not available: {}", e))?;

        let empty = vec![];
        let items = response["items"].as_array().unwrap_or(&empty);
        let mut networks = Vec::new();

        for item in items {
            let name = item["metadata"]["name"]
                .as_str()
                .unwrap_or("unknown")
                .to_string();
            networks.push(Network {
                name,
                namespace: namespace.to_string(),
                network_type: NetworkType::Multus,
                cidr: None,
                vlan_id: None,
            });
        }

        debug!("Found {} NADs", networks.len());
        Ok(networks)
    }

    /// Attach a network to a VM by updating its spec
    pub async fn attach_network(
        &self,
        namespace: &str,
        vm_name: &str,
        network_name: &str,
        interface_name: Option<&str>,
    ) -> Result<()> {
        info!(
            "Attaching network {} to VM {}/{} (interface: {:?})",
            network_name, namespace, vm_name, interface_name
        );

        let iface_name = interface_name.unwrap_or(network_name);
        debug!("Resolved interface name: '{}'", iface_name);

        // Get the current VM spec
        debug!("Fetching current VM spec for {}/{}", namespace, vm_name);
        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;
        debug!("VM spec fetched, current networks={:?} interfaces={:?}",
            vm.spec.template.spec.networks.as_ref().map(|n| n.len()),
            vm.spec.template.spec.domain.devices.interfaces.as_ref().map(|i| i.len())
        );

        // Add network to spec
        let networks = vm.spec.template.spec.networks.get_or_insert_with(Vec::new);
        if networks.iter().any(|n| n.name == iface_name) {
            tracing::warn!("Network interface '{}' already exists on VM {}/{}", iface_name, namespace, vm_name);
            return Err(AppError::ValidationError(format!(
                "Network interface '{}' already exists on VM",
                iface_name
            )));
        }
        networks.push(virt::NetworkSpec {
            name: iface_name.to_string(),
            pod: None,
        });

        // Add interface to devices
        let interfaces = vm
            .spec
            .template
            .spec
            .domain
            .devices
            .interfaces
            .get_or_insert_with(Vec::new);
        interfaces.push(virt::Interface {
            name: iface_name.to_string(),
            masquerade: None,
        });

        debug!("Added network spec and interface for '{}'", iface_name);

        // Apply updated VM spec
        debug!("Applying updated VM spec for {}/{}", namespace, vm_name);
        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
        api.replace(vm_name, &PostParams::default(), &vm).await?;

        info!(
            "Network {} attached to VM {}/{} successfully",
            network_name, namespace, vm_name
        );

        Ok(())
    }

    /// Detach a network from a VM by updating its spec
    pub async fn detach_network(
        &self,
        namespace: &str,
        vm_name: &str,
        network_name: &str,
    ) -> Result<()> {
        info!(
            "Detaching network {} from VM {}/{}",
            network_name, namespace, vm_name
        );

        debug!("Fetching current VM spec for detach: {}/{}", namespace, vm_name);
        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        // Remove network from spec
        if let Some(networks) = &mut vm.spec.template.spec.networks {
            let before = networks.len();
            networks.retain(|n| n.name != network_name);
            debug!("Removed network '{}' from spec: {} -> {} entries", network_name, before, networks.len());
        }

        // Remove interface from devices
        if let Some(interfaces) = &mut vm.spec.template.spec.domain.devices.interfaces {
            let before = interfaces.len();
            interfaces.retain(|i| i.name != network_name);
            debug!("Removed interface '{}' from devices: {} -> {} entries", network_name, before, interfaces.len());
        }

        debug!("Applying updated VM spec for detach: {}/{}", namespace, vm_name);
        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
        api.replace(vm_name, &PostParams::default(), &vm).await?;

        info!(
            "Network {} detached from VM {}/{} successfully",
            network_name, namespace, vm_name
        );

        Ok(())
    }
}
