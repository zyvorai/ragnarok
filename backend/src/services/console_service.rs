// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::services::cluster_manager::ClusterManager;
use kube::Client;

pub struct ConsoleService {
    clusters: Arc<ClusterManager>,
}

#[derive(Debug, Clone)]
pub enum ConsoleType {
    Vnc,
    Serial,
}

impl ConsoleService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self { clusters }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    /// Extra virtctl arguments for cluster targeting (`--kubeconfig`, path).
    pub async fn virtctl_kubeconfig_args(
        &self,
        cluster_id: Option<&str>,
    ) -> Result<Vec<String>> {
        match self.clusters.kubeconfig_path(cluster_id).await? {
            Some(path) if !path.is_empty() => Ok(vec![
                "--kubeconfig".to_string(),
                path,
            ]),
            _ => Ok(vec![]),
        }
    }

    /// Check if console access is available for a VM (VMI must exist = VM is running)
    pub async fn is_console_available(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<bool> {
        let client = self.client(cluster_id).await?;
        let vmi = crate::kube::virt::get_vmi(client, namespace, vm_name).await?;
        Ok(vmi.is_some())
    }

    /// Get the KubeVirt subresource WebSocket URL for console access
    pub fn get_subresource_url(
        namespace: &str,
        vm_name: &str,
        console_type: &ConsoleType,
    ) -> Result<String> {
        crate::routes::validate_k8s_name(namespace, "Namespace")?;
        crate::routes::validate_k8s_name(vm_name, "VM name")?;
        let subresource = match console_type {
            ConsoleType::Serial => "console",
            ConsoleType::Vnc => "vnc",
        };
        Ok(format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{namespace}/virtualmachineinstances/{vm_name}/{subresource}"
        ))
    }
}
