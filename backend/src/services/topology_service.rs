// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use k8s_openapi::api::core::v1::{PersistentVolumeClaim, Pod};
use kube::api::ListParams;
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyGraph {
    pub nodes: Vec<TopologyNode>,
    pub edges: Vec<TopologyEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyNode {
    pub id: String,
    pub label: String,
    pub node_type: String, // "vm", "k8s_node", "pvc", "storageclass", "network", "pod"
    pub status: Option<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyEdge {
    pub source: String,
    pub target: String,
    pub edge_type: String, // "runs_on", "uses_pvc", "pvc_class", "attached_network", "launcher_pod"
    pub label: Option<String>,
}

pub struct TopologyService {
    kube: ClusterKube,
}

impl TopologyService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Build a topology graph for a single VM.
    pub async fn build_vm_topology(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<TopologyGraph> {
        let client = self.kube.client(cluster_id).await?;
        self.build_vm_topology_with_client(client, namespace, name)
            .await
    }

    async fn build_vm_topology_with_client(
        &self,
        client: Client,
        namespace: &str,
        name: &str,
    ) -> Result<TopologyGraph> {
        let mut nodes: Vec<TopologyNode> = Vec::new();
        let mut edges: Vec<TopologyEdge> = Vec::new();

        // 1. Get the VM
        let vm = virt::get_vm(client.clone(), namespace, name)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to get VM {}: {}", name, e)))?;

        let vm_id = format!("vm:{}/{}", namespace, name);
        let vm_status = vm
            .status
            .as_ref()
            .map(|s| {
                if s.ready.unwrap_or(false) {
                    "Running".to_string()
                } else if s.created.unwrap_or(false) {
                    "Created".to_string()
                } else {
                    "Stopped".to_string()
                }
            })
            .unwrap_or_else(|| "Unknown".to_string());

        nodes.push(TopologyNode {
            id: vm_id.clone(),
            label: name.to_string(),
            node_type: "vm".to_string(),
            status: Some(vm_status),
            metadata: serde_json::json!({
                "namespace": namespace,
                "name": name,
            }),
        });

        // 2. Get the VMI to find the node it runs on (may be None for stopped VMs)
        let vmi = virt::get_vmi(client.clone(), namespace, name)
            .await
            .ok()
            .flatten();

        if let Some(ref vmi_obj) = vmi {
            if let Some(ref status) = vmi_obj.status {
                if let Some(ref node_name) = status.node_name {
                    let node_id = format!("k8s_node:{}", node_name);
                    nodes.push(TopologyNode {
                        id: node_id.clone(),
                        label: node_name.clone(),
                        node_type: "k8s_node".to_string(),
                        status: Some("Ready".to_string()),
                        metadata: serde_json::json!({
                            "name": node_name,
                        }),
                    });
                    edges.push(TopologyEdge {
                        source: vm_id.clone(),
                        target: node_id,
                        edge_type: "runs_on".to_string(),
                        label: Some("runs on".to_string()),
                    });
                }
            }
        }

        // 3. Process volumes - find PVCs and their StorageClasses
        let template_spec = &vm.spec.template.spec;
        if let Some(ref volumes) = template_spec.volumes {
            let pvc_api: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), namespace);

            for vol in volumes {
                if let Some(ref pvc_source) = vol.persistent_volume_claim {
                    let claim_name = &pvc_source.claim_name;
                    let pvc_id = format!("pvc:{}/{}", namespace, claim_name);

                    let mut pvc_status = None;
                    let mut storage_class_name = None;

                    // Fetch PVC details
                    match pvc_api.get(claim_name).await {
                        Ok(pvc) => {
                            pvc_status = pvc
                                .status
                                .as_ref()
                                .and_then(|s| s.phase.as_deref())
                                .map(|p| p.to_string());
                            storage_class_name = pvc.spec.as_ref().and_then(|s| {
                                s.storage_class_name.clone()
                            });
                        }
                        Err(e) => {
                            tracing::warn!("Failed to get PVC {}: {}", claim_name, e);
                        }
                    }

                    nodes.push(TopologyNode {
                        id: pvc_id.clone(),
                        label: claim_name.clone(),
                        node_type: "pvc".to_string(),
                        status: pvc_status,
                        metadata: serde_json::json!({
                            "namespace": namespace,
                            "name": claim_name,
                        }),
                    });
                    edges.push(TopologyEdge {
                        source: vm_id.clone(),
                        target: pvc_id.clone(),
                        edge_type: "uses_pvc".to_string(),
                        label: Some(format!("volume: {}", vol.name)),
                    });

                    // StorageClass edge
                    if let Some(ref sc_name) = storage_class_name {
                        let sc_id = format!("storageclass:{}", sc_name);
                        // We'll deduplicate later; add the node now
                        nodes.push(TopologyNode {
                            id: sc_id.clone(),
                            label: sc_name.clone(),
                            node_type: "storageclass".to_string(),
                            status: None,
                            metadata: serde_json::json!({
                                "name": sc_name,
                            }),
                        });
                        edges.push(TopologyEdge {
                            source: pvc_id,
                            target: sc_id,
                            edge_type: "pvc_class".to_string(),
                            label: Some("storage class".to_string()),
                        });
                    }
                }
            }
        }

        // 4. Process networks
        if let Some(ref networks) = template_spec.networks {
            for net in networks {
                let net_id = format!("network:{}/{}", namespace, net.name);
                nodes.push(TopologyNode {
                    id: net_id.clone(),
                    label: net.name.clone(),
                    node_type: "network".to_string(),
                    status: None,
                    metadata: serde_json::json!({
                        "name": &net.name,
                        "is_pod_network": net.pod.is_some(),
                    }),
                });
                edges.push(TopologyEdge {
                    source: vm_id.clone(),
                    target: net_id,
                    edge_type: "attached_network".to_string(),
                    label: Some(net.name.clone()),
                });
            }
        }

        // 5. Find the virt-launcher pod
        let pods_api: Api<Pod> = Api::namespaced(client.clone(), namespace);
        crate::routes::validate_selector_value(name, "VM name")?;
        let lp = ListParams::default().labels(&format!("kubevirt.io/domain={}", name));
        match pods_api.list(&lp).await {
            Ok(pod_list) => {
                if let Some(pod) = pod_list.items.first() {
                    let pod_name = pod
                        .metadata
                        .name
                        .as_deref()
                        .unwrap_or("unknown")
                        .to_string();
                    let pod_id = format!("pod:{}/{}", namespace, pod_name);
                    let pod_phase = pod
                        .status
                        .as_ref()
                        .and_then(|s| s.phase.as_deref())
                        .map(|p| p.to_string());

                    nodes.push(TopologyNode {
                        id: pod_id.clone(),
                        label: pod_name,
                        node_type: "pod".to_string(),
                        status: pod_phase,
                        metadata: serde_json::json!({
                            "namespace": namespace,
                            "role": "virt-launcher",
                        }),
                    });
                    edges.push(TopologyEdge {
                        source: vm_id.clone(),
                        target: pod_id,
                        edge_type: "launcher_pod".to_string(),
                        label: Some("launcher pod".to_string()),
                    });
                }
            }
            Err(e) => {
                tracing::warn!("Failed to list pods for VM {}: {}", name, e);
            }
        }

        Ok(TopologyGraph { nodes, edges })
    }

    /// Build a topology graph for all VMs in the given namespace scope.
    pub async fn build_cluster_topology(
        &self,
        cluster_id: Option<&str>,
        scope: crate::namespace_scope::NamespaceScope,
    ) -> Result<TopologyGraph> {
        let client = self.kube.client(cluster_id).await?;
        let vms = crate::kube::scoped_list::list_vms(client.clone(), &scope)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list VMs: {}", e)))?;

        let mut all_nodes: Vec<TopologyNode> = Vec::new();
        let mut all_edges: Vec<TopologyEdge> = Vec::new();

        for vm in &vms {
            let vm_name = vm
                .metadata
                .name
                .as_deref()
                .unwrap_or_default();
            let namespace = vm
                .metadata
                .namespace
                .as_deref()
                .unwrap_or("default");

            if vm_name.is_empty() {
                continue;
            }

            match self
                .build_vm_topology_with_client(client.clone(), namespace, vm_name)
                .await
            {
                Ok(graph) => {
                    all_nodes.extend(graph.nodes);
                    all_edges.extend(graph.edges);
                }
                Err(e) => {
                    tracing::warn!(
                        "Failed to build topology for VM {}: {}",
                        vm_name,
                        e
                    );
                }
            }
        }

        // Deduplicate nodes by id (keep first occurrence)
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut deduped_nodes: Vec<TopologyNode> = Vec::new();
        for node in all_nodes {
            if !seen.contains_key(&node.id) {
                seen.insert(node.id.clone(), deduped_nodes.len());
                deduped_nodes.push(node);
            }
        }

        Ok(TopologyGraph {
            nodes: deduped_nodes,
            edges: all_edges,
        })
    }
}
