// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::kube::virt;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use crate::services::event_service::{EventService, K8sEvent};
use k8s_openapi::api::core::v1::Pod;
use kube::api::ListParams;
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkDiagnostics {
    pub vm_name: String,
    pub namespace: String,
    pub interfaces: Vec<NetworkInterfaceDetail>,
    pub dns_status: Option<DnsStatus>,
    pub network_events: Vec<K8sEvent>,
    pub issues: Vec<NetworkIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceDetail {
    pub name: String,
    pub ip_address: Option<String>,
    pub mac_address: Option<String>,
    pub network_type: String,
    pub network_name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsStatus {
    pub cluster_dns: String,
    pub dns_policy: String,
    pub search_domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkIssue {
    pub severity: String,
    pub title: String,
    pub description: String,
    pub interface: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectivityTestResult {
    pub target: String,
    pub reachable: bool,
    pub latency_ms: Option<f64>,
    pub error: Option<String>,
}

pub struct NetworkDebugService {
    kube: ClusterKube,
}

impl NetworkDebugService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Perform full network diagnostics for a VM.
    pub async fn diagnose(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        event_service: &EventService,
    ) -> Result<NetworkDiagnostics> {
        let client = self.kube.client(cluster_id).await?;
        let vm = virt::get_vm(client.clone(), namespace, vm_name).await?;

        let spec_networks = vm
            .spec
            .template
            .spec
            .networks
            .as_ref()
            .cloned()
            .unwrap_or_default();
        let spec_interfaces = vm
            .spec
            .template
            .spec
            .domain
            .devices
            .interfaces
            .as_ref()
            .cloned()
            .unwrap_or_default();

        // 2. Get VMI to extract runtime interface info
        let vmi = virt::get_vmi(client.clone(), namespace, vm_name).await?;

        let vmi_interfaces = vmi
            .as_ref()
            .and_then(|v| v.status.as_ref())
            .and_then(|s| s.interfaces.as_ref())
            .cloned()
            .unwrap_or_default();

        // 3. Build interface details by correlating spec and runtime
        let mut interfaces: Vec<NetworkInterfaceDetail> = Vec::new();

        for spec_iface in &spec_interfaces {
            // Find the matching network spec to determine type
            let network_type = spec_networks
                .iter()
                .find(|n| n.name == spec_iface.name)
                .map(|n| {
                    if n.pod.is_some() {
                        "pod".to_string()
                    } else {
                        "multus".to_string()
                    }
                })
                .unwrap_or_else(|| "unknown".to_string());

            let network_name = spec_networks
                .iter()
                .find(|n| n.name == spec_iface.name)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| spec_iface.name.clone());

            // Find runtime info from VMI
            let runtime_iface = vmi_interfaces
                .iter()
                .find(|vi| vi.name == spec_iface.name);

            let ip_address = runtime_iface.and_then(|ri| ri.ip_address.clone());

            let status = if vmi.is_some() {
                if ip_address.is_some() {
                    "up".to_string()
                } else {
                    "down".to_string()
                }
            } else {
                "unknown".to_string()
            };

            interfaces.push(NetworkInterfaceDetail {
                name: spec_iface.name.clone(),
                ip_address,
                mac_address: None,
                network_type,
                network_name,
                status,
            });
        }

        // 4. Get virt-launcher pod for DNS config
        let dns_status = self.get_dns_status(&client, namespace, vm_name).await;

        let network_events = event_service
            .get_vm_events(cluster_id, namespace, vm_name)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|e| {
                let reason = e.reason.as_deref().unwrap_or("");
                let message = e.message.as_deref().unwrap_or("").to_lowercase();
                reason.contains("Network")
                    || reason.contains("network")
                    || message.contains("network")
                    || message.contains("interface")
                    || message.contains("ip address")
                    || message.contains("dns")
                    || message.contains("dhcp")
            })
            .collect::<Vec<_>>();

        // 6. Analyze for issues
        let mut issues: Vec<NetworkIssue> = Vec::new();

        // Check for interfaces without IP
        for iface in &interfaces {
            if iface.status == "down" && vmi.is_some() {
                issues.push(NetworkIssue {
                    severity: "warning".to_string(),
                    title: "No IP assigned".to_string(),
                    description: format!(
                        "Interface '{}' has no IP address assigned. The guest may not have \
                         configured DHCP or the network is not providing addresses.",
                        iface.name
                    ),
                    interface: Some(iface.name.clone()),
                });
            }
        }

        // Check for duplicate network attachments
        let mut seen_networks: Vec<String> = Vec::new();
        for iface in &interfaces {
            if seen_networks.contains(&iface.network_name) {
                issues.push(NetworkIssue {
                    severity: "warning".to_string(),
                    title: "Duplicate network attachment".to_string(),
                    description: format!(
                        "Network '{}' is attached multiple times to this VM.",
                        iface.network_name
                    ),
                    interface: Some(iface.name.clone()),
                });
            }
            seen_networks.push(iface.network_name.clone());
        }

        // Surface warning events as issues
        for event in &network_events {
            if event.event_type.as_deref() == Some("Warning") {
                issues.push(NetworkIssue {
                    severity: "warning".to_string(),
                    title: event
                        .reason
                        .clone()
                        .unwrap_or_else(|| "Network event".to_string()),
                    description: event
                        .message
                        .clone()
                        .unwrap_or_else(|| "No details available".to_string()),
                    interface: None,
                });
            }
        }

        // Check DNS policy
        if let Some(ref dns) = dns_status {
            if dns.dns_policy == "Default" && dns.search_domains.is_empty() {
                issues.push(NetworkIssue {
                    severity: "info".to_string(),
                    title: "Using node DNS".to_string(),
                    description:
                        "DNS policy is 'Default' with no custom DNS config. The VM will use \
                         the node's DNS settings rather than cluster DNS. This means \
                         Kubernetes service discovery may not work from within the guest."
                            .to_string(),
                    interface: None,
                });
            }
        }

        // No interfaces at all
        if interfaces.is_empty() {
            issues.push(NetworkIssue {
                severity: "warning".to_string(),
                title: "No network interfaces".to_string(),
                description: "This VM has no network interfaces configured.".to_string(),
                interface: None,
            });
        }

        Ok(NetworkDiagnostics {
            vm_name: vm_name.to_string(),
            namespace: namespace.to_string(),
            interfaces,
            dns_status,
            network_events,
            issues,
        })
    }

    /// Test connectivity to a target from a VM.
    ///
    /// This is a heuristic check since we cannot execute commands inside the
    /// guest without the guest agent. We check whether the target looks like
    /// a Kubernetes service or an IP, and return an estimated result.
    pub async fn test_connectivity(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        _vm_name: &str,
        target: &str,
    ) -> Result<ConnectivityTestResult> {
        let client = self.kube.client(cluster_id).await?;
        // If target looks like a K8s service name (no dots or has .svc suffix)
        if !target.contains('.') || target.contains(".svc") {
            let svc_name = target.split('.').next().unwrap_or(target);
            let svc_ns = target
                .split('.')
                .nth(1)
                .unwrap_or(namespace);

            let url = format!("/api/v1/namespaces/{}/services/{}", svc_ns, svc_name);
            let request = match http::Request::get(&url).body(vec![]) {
                Ok(r) => r,
                Err(e) => {
                    return Ok(ConnectivityTestResult {
                        target: target.to_string(),
                        reachable: false,
                        latency_ms: None,
                        error: Some(format!("Failed to build request: {}", e)),
                    });
                }
            };

            match client.request::<serde_json::Value>(request).await {
                Ok(_) => {
                    return Ok(ConnectivityTestResult {
                        target: target.to_string(),
                        reachable: true,
                        latency_ms: None,
                        error: Some(
                            "Note: service exists in the cluster. Actual connectivity \
                             from the guest requires the QEMU guest agent."
                                .to_string(),
                        ),
                    });
                }
                Err(_) => {
                    return Ok(ConnectivityTestResult {
                        target: target.to_string(),
                        reachable: false,
                        latency_ms: None,
                        error: Some(format!(
                            "Service '{}' not found in namespace '{}'",
                            svc_name, svc_ns
                        )),
                    });
                }
            }
        }

        // For IP addresses or external hostnames, we can only do a heuristic check
        Ok(ConnectivityTestResult {
            target: target.to_string(),
            reachable: false,
            latency_ms: None,
            error: Some(
                "Cannot verify connectivity to external targets without the QEMU guest agent. \
                 Ensure the VM has network access and the target is reachable from the pod network."
                    .to_string(),
            ),
        })
    }

    /// Extract DNS configuration from the virt-launcher pod.
    async fn get_dns_status(
        &self,
        client: &Client,
        namespace: &str,
        vm_name: &str,
    ) -> Option<DnsStatus> {
        let pod_api: Api<Pod> = Api::namespaced(client.clone(), namespace);
        if crate::routes::validate_selector_value(vm_name, "VM name").is_err() {
            return None;
        }
        let lp = ListParams::default().labels(&format!("kubevirt.io/domain={}", vm_name));

        let pods = match pod_api.list(&lp).await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!(
                    "Failed to list pods for DNS check on VM {}: {}",
                    vm_name,
                    e
                );
                return None;
            }
        };

        let pod = pods.into_iter().next()?;
        let spec = pod.spec.as_ref()?;

        let dns_policy = spec
            .dns_policy
            .clone()
            .unwrap_or_else(|| "ClusterFirst".to_string());

        let (cluster_dns, search_domains) = if let Some(dns_config) = &spec.dns_config {
            let nameservers = dns_config.nameservers.clone().unwrap_or_default();
            let searches = dns_config.searches.clone().unwrap_or_default();
            (
                nameservers.first().cloned().unwrap_or_else(|| "10.96.0.10".to_string()),
                searches,
            )
        } else {
            ("10.96.0.10".to_string(), Vec::new())
        };

        Some(DnsStatus {
            cluster_dns,
            dns_policy,
            search_domains,
        })
    }
}
