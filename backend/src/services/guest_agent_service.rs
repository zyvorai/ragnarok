// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::kube::virt;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use kube::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestInfo {
    pub hostname: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
    pub timezone: Option<String>,
    pub agent_connected: bool,
    pub filesystems: Vec<GuestFilesystem>,
    pub users: Vec<GuestUser>,
    pub interfaces: Vec<GuestInterface>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestFilesystem {
    pub name: String,
    pub mount_point: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestUser {
    pub username: String,
    pub domain: Option<String>,
    pub login_time: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestInterface {
    pub name: String,
    pub ip_addresses: Vec<String>,
    pub mac: Option<String>,
}

pub struct GuestAgentService {
    kube: ClusterKube,
}

impl GuestAgentService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Get guest agent information for a VM.
    ///
    /// Checks whether the QEMU guest agent is connected by inspecting VMI
    /// conditions, then queries the KubeVirt subresource APIs for OS info,
    /// filesystem list, and user list.
    pub async fn get_guest_info(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<GuestInfo> {
        crate::routes::validate_k8s_name(namespace, "Namespace")?;
        crate::routes::validate_k8s_name(name, "VM name")?;

        let client = self.kube.client(cluster_id).await?;
        let vmi = virt::get_vmi(client.clone(), namespace, name).await?;

        let agent_connected = vmi
            .as_ref()
            .and_then(|v| v.status.as_ref())
            .and_then(|s| s.conditions.as_ref())
            .map(|conditions| {
                conditions.iter().any(|c| {
                    c.condition_type == "AgentConnected" && c.status == "True"
                })
            })
            .unwrap_or(false);

        if !agent_connected {
            tracing::debug!(
                "Guest agent not connected for VM {}/{}",
                namespace,
                name
            );
            return Ok(GuestInfo {
                hostname: None,
                os_name: None,
                os_version: None,
                kernel_version: None,
                timezone: None,
                agent_connected: false,
                filesystems: Vec::new(),
                users: Vec::new(),
                interfaces: Vec::new(),
            });
        }

        // 2. Fetch guest OS info via subresource API
        let (hostname, os_name, os_version, kernel_version, timezone) =
            self.fetch_guest_os_info(&client, namespace, name).await;

        let filesystems = self.fetch_filesystems(&client, namespace, name).await;
        let users = self.fetch_users(&client, namespace, name).await;

        // 5. Build interface list from VMI status (available even without subresource API)
        let interfaces = vmi
            .as_ref()
            .and_then(|v| v.status.as_ref())
            .and_then(|s| s.interfaces.as_ref())
            .map(|ifaces| {
                ifaces
                    .iter()
                    .map(|i| GuestInterface {
                        name: i.name.clone(),
                        ip_addresses: i
                            .ip_address
                            .as_ref()
                            .map(|ip| vec![ip.clone()])
                            .unwrap_or_default(),
                        mac: None,
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(GuestInfo {
            hostname,
            os_name,
            os_version,
            kernel_version,
            timezone,
            agent_connected: true,
            filesystems,
            users,
            interfaces,
        })
    }

    /// Fetch guest OS info from the KubeVirt subresource API.
    /// Returns (hostname, os_name, os_version, kernel_version, timezone).
    async fn fetch_guest_os_info(
        &self,
        client: &Client,
        namespace: &str,
        name: &str,
    ) -> (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) {
        let url = format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachineinstances/{}/guestosinfo",
            namespace, name
        );
        let request = match http::Request::get(&url).body(vec![]) {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("Failed to build guestosinfo request: {}", e);
                return (None, None, None, None, None);
            }
        };

        let response: serde_json::Value = match client.request(request).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("Guest OS info not available for {}/{}: {}", namespace, name, e);
                return (None, None, None, None, None);
            }
        };

        let hostname = response["hostname"].as_str().map(String::from);
        let os_name = response["os"]["name"].as_str().map(String::from);
        let os_version = response["os"]["version"].as_str().map(String::from);
        let kernel_version = response["os"]["kernelRelease"].as_str().map(String::from);
        let timezone = response["timezone"].as_str().map(String::from);

        (hostname, os_name, os_version, kernel_version, timezone)
    }

    /// Fetch filesystem list from the KubeVirt subresource API.
    async fn fetch_filesystems(
        &self,
        client: &Client,
        namespace: &str,
        name: &str,
    ) -> Vec<GuestFilesystem> {
        let url = format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachineinstances/{}/filesystemlist",
            namespace, name
        );
        let request = match http::Request::get(&url).body(vec![]) {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("Failed to build filesystemlist request: {}", e);
                return Vec::new();
            }
        };

        let response: serde_json::Value = match client.request(request).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(
                    "Filesystem list not available for {}/{}: {}",
                    namespace,
                    name,
                    e
                );
                return Vec::new();
            }
        };

        let empty = vec![];
        let items = response["items"].as_array().unwrap_or(&empty);

        items
            .iter()
            .map(|item| {
                let disk_name = item["diskName"]
                    .as_str()
                    .unwrap_or("unknown")
                    .to_string();
                let mount_point = item["mountPoint"]
                    .as_str()
                    .unwrap_or("/")
                    .to_string();
                let fs_type = item["fileSystemType"]
                    .as_str()
                    .unwrap_or("unknown")
                    .to_string();
                let total_bytes = item["totalBytes"].as_u64().unwrap_or(0);
                let used_bytes = item["usedBytes"].as_u64().unwrap_or(0);
                let usage_percent = if total_bytes > 0 {
                    (used_bytes as f64 / total_bytes as f64) * 100.0
                } else {
                    0.0
                };

                GuestFilesystem {
                    name: disk_name,
                    mount_point,
                    fs_type,
                    total_bytes,
                    used_bytes,
                    usage_percent,
                }
            })
            .collect()
    }

    /// Fetch user list from the KubeVirt subresource API.
    async fn fetch_users(
        &self,
        client: &Client,
        namespace: &str,
        name: &str,
    ) -> Vec<GuestUser> {
        let url = format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{}/virtualmachineinstances/{}/userlist",
            namespace, name
        );
        let request = match http::Request::get(&url).body(vec![]) {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("Failed to build userlist request: {}", e);
                return Vec::new();
            }
        };

        let response: serde_json::Value = match client.request(request).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(
                    "User list not available for {}/{}: {}",
                    namespace,
                    name,
                    e
                );
                return Vec::new();
            }
        };

        let empty = vec![];
        let items = response["items"].as_array().unwrap_or(&empty);

        items
            .iter()
            .map(|item| {
                let username = item["userName"]
                    .as_str()
                    .unwrap_or("unknown")
                    .to_string();
                let domain = item["domain"].as_str().map(String::from);
                let login_time = item["loginTime"].as_f64();

                GuestUser {
                    username,
                    domain,
                    login_time,
                }
            })
            .collect()
    }
}
