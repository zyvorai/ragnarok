use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::{Network, NetworkType};
use kube::api::PostParams;
use kube::{Api, Client};
use tracing::info;

pub struct NetworkService {
    client: Client,
}

impl NetworkService {
    pub async fn new() -> Result<Self> {
        let client = crate::kube::create_client().await?;
        Ok(Self { client })
    }

    /// List available networks in a namespace
    /// Returns the default pod network plus any detected NetworkAttachmentDefinitions
    pub async fn list_networks(&self, namespace: Option<&str>) -> Result<Vec<Network>> {
        let ns = namespace.unwrap_or("default");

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

        Ok(networks)
    }

    /// Try to list NetworkAttachmentDefinition CRDs (Multus)
    async fn list_net_attach_defs(&self, namespace: &str) -> anyhow::Result<Vec<Network>> {
        crate::routes::validate_k8s_name(namespace, "Namespace")
            .map_err(|_| anyhow::anyhow!("Invalid namespace: {}", namespace))?;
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

        // Get the current VM spec
        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        // Add network to spec
        let networks = vm.spec.template.spec.networks.get_or_insert_with(Vec::new);
        if networks.iter().any(|n| n.name == iface_name) {
            tracing::warn!(
                "Network interface '{}' already exists on VM {}/{}",
                iface_name,
                namespace,
                vm_name
            );
            return Err(AppError::ValidationError(format!(
                "Network interface '{}' already exists on VM",
                iface_name
            )));
        }
        networks.push(virt::NetworkSpec {
            name: iface_name.to_string(),
            pod: None,
            multus: None,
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
            bridge: None,
        });

        // Apply updated VM spec (Kubernetes enforces optimistic concurrency via resourceVersion)
        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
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

        if network_name == "default" {
            return Err(AppError::ValidationError(
                "Cannot detach the default pod network".to_string(),
            ));
        }

        let mut vm = virt::get_vm(self.client.clone(), namespace, vm_name).await?;

        // Remove network from spec
        if let Some(networks) = &mut vm.spec.template.spec.networks {
            networks.retain(|n| n.name != network_name);
        }

        // Remove interface from devices
        if let Some(interfaces) = &mut vm.spec.template.spec.domain.devices.interfaces {
            interfaces.retain(|i| i.name != network_name);
        }

        let api: Api<virt::VirtualMachine> = Api::namespaced(self.client.clone(), namespace);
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
            "Network {} detached from VM {}/{} successfully",
            network_name, namespace, vm_name
        );

        Ok(())
    }
}
