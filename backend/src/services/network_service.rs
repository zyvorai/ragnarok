// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::{Network, NetworkType};
use crate::services::cluster_manager::ClusterManager;
use kube::api::PostParams;
use kube::{Api, Client};
use tracing::info;

pub struct NetworkService {
    clusters: Arc<ClusterManager>,
}

impl NetworkService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self { clusters }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    /// List available networks in the given namespace scope.
    pub async fn list_networks(
        &self,
        cluster_id: Option<&str>,
        scope: crate::namespace_scope::NamespaceScope,
    ) -> Result<Vec<Network>> {
        let client = self.client(cluster_id).await?;
        let namespaces: Vec<String> = match &scope {
            crate::namespace_scope::NamespaceScope::ClusterWide => {
                let api: kube::Api<k8s_openapi::api::core::v1::Namespace> =
                    kube::Api::all(client.clone());
                api.list(&kube::api::ListParams::default().limit(500))
                    .await
                    .map(|l| {
                        l.items
                            .into_iter()
                            .filter_map(|n| n.metadata.name)
                            .filter(|ns| crate::namespace_scope::include_namespace(ns, &scope))
                            .collect()
                    })
                    .unwrap_or_else(|_| vec!["default".to_string()])
            }
            crate::namespace_scope::NamespaceScope::Namespaces(ns) => ns.clone(),
        };

        let mut networks = Vec::new();
        for ns in namespaces {
            networks.extend(self.list_networks_in_namespace(client.clone(), &ns).await?);
        }
        Ok(networks)
    }

    async fn list_networks_in_namespace(&self, client: Client, ns: &str) -> Result<Vec<Network>> {
        let mut networks = vec![Network {
            name: "pod-network".to_string(),
            namespace: ns.to_string(),
            network_type: NetworkType::Default,
            cidr: Some("10.244.0.0/16".to_string()),
            vlan_id: None,
        }];

        match self.list_net_attach_defs(client, ns).await {
            Ok(nad_networks) => networks.extend(nad_networks),
            Err(_) => {
                tracing::debug!(
                    "No NetworkAttachmentDefinitions in {ns}; listing pod-network only"
                );
            }
        }

        Ok(networks)
    }

    /// Try to list NetworkAttachmentDefinition CRDs (Multus)
    async fn list_net_attach_defs(
        &self,
        client: Client,
        namespace: &str,
    ) -> anyhow::Result<Vec<Network>> {
        crate::routes::validate_k8s_name(namespace, "Namespace")
            .map_err(|_| anyhow::anyhow!("Invalid namespace: {}", namespace))?;
        let url = format!(
            "/apis/k8s.cni.cncf.io/v1/namespaces/{}/network-attachment-definitions",
            namespace
        );
        let request = http::Request::get(&url)
            .body(vec![])
            .map_err(|e| anyhow::anyhow!("Failed to build NAD request: {}", e))?;

        let response: serde_json::Value = client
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
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        network_name: &str,
        interface_name: Option<&str>,
    ) -> Result<()> {
        info!(
            "Attaching network {} to VM {}/{} (interface: {:?})",
            network_name, namespace, vm_name, interface_name
        );

        let client = self.client(cluster_id).await?;
        let iface_name = interface_name.unwrap_or(network_name);

        let mut vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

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
            ports: None,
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
            "Network {} attached to VM {}/{} successfully",
            network_name, namespace, vm_name
        );

        Ok(())
    }

    /// Detach a network from a VM by updating its spec
    pub async fn detach_network(
        &self,
        cluster_id: Option<&str>,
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

        let client = self.client(cluster_id).await?;
        let mut vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

        if let Some(networks) = &mut vm.spec.template.spec.networks {
            networks.retain(|n| n.name != network_name);
        }

        if let Some(interfaces) = &mut vm.spec.template.spec.domain.devices.interfaces {
            interfaces.retain(|i| i.name != network_name);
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
            "Network {} detached from VM {}/{} successfully",
            network_name, namespace, vm_name
        );

        Ok(())
    }
}
