// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Per-VM external exposure: a NodePort or LoadBalancer (MetalLB) `Service` selecting the
//! VM's virt-launcher pod, plus the masquerade-interface `ports` patch KubeVirt requires to
//! actually forward that traffic into the guest (see `kube::virt::InterfacePort`'s doc
//! comment). One `vm_exposures` DB row per VM records intent; the live `Service` is always
//! re-read for the actual reachable address rather than trusted from the DB.

use std::sync::Arc;

use k8s_openapi::api::core::v1::{Node, Service, ServicePort, ServiceSpec};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::{ObjectMeta, OwnerReference};
use k8s_openapi::apimachinery::pkg::util::intstr::IntOrString;
use kube::api::{Api, DeleteParams, Patch, PatchParams, PostParams};
use kube::Client;
use serde::Serialize;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::models::{ExposedPort, ExposureMode, VmExposureSpec};
use crate::services::cluster_manager::ClusterManager;

pub fn service_name(vm_name: &str) -> String {
    format!("{vm_name}-expose")
}

#[derive(Debug, Clone, Serialize)]
pub struct NamedNodePort {
    pub name: String,
    pub node_port: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmExposureStatus {
    pub mode: ExposureMode,
    pub ports: Vec<ExposedPort>,
    pub service_name: String,
    pub node_ports: Option<Vec<NamedNodePort>>,
    pub node_addresses: Option<Vec<String>>,
    pub load_balancer_ip: Option<String>,
    pub ready: bool,
}

pub struct ExposureService {
    db: DbPool,
    clusters: Arc<ClusterManager>,
}

impl ExposureService {
    pub fn new(db: DbPool, clusters: Arc<ClusterManager>) -> Self {
        Self { db, clusters }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    pub fn validate_spec(spec: &VmExposureSpec) -> Result<()> {
        if spec.ports.is_empty() {
            return Err(AppError::ValidationError(
                "exposure.ports must list at least one port".to_string(),
            ));
        }
        let mut names = std::collections::HashSet::new();
        for p in &spec.ports {
            if p.name.trim().is_empty() {
                return Err(AppError::ValidationError(
                    "each exposed port needs a non-empty name".to_string(),
                ));
            }
            if !names.insert(p.name.clone()) {
                return Err(AppError::ValidationError(format!(
                    "duplicate exposed port name '{}'",
                    p.name
                )));
            }
            if !matches!(p.protocol.to_uppercase().as_str(), "TCP" | "UDP") {
                return Err(AppError::ValidationError(format!(
                    "unsupported exposed port protocol '{}' (must be TCP or UDP)",
                    p.protocol
                )));
            }
        }
        Ok(())
    }

    fn build_service(
        vm_name: &str,
        namespace: &str,
        vm_uid: &str,
        spec: &VmExposureSpec,
    ) -> Service {
        let ports: Vec<ServicePort> = spec
            .ports
            .iter()
            .map(|p| ServicePort {
                name: Some(p.name.clone()),
                port: p.port as i32,
                target_port: Some(IntOrString::Int(p.target_port.unwrap_or(p.port) as i32)),
                protocol: Some(p.protocol.to_uppercase()),
                node_port: if spec.mode == ExposureMode::NodePort {
                    p.node_port.map(|np| np as i32)
                } else {
                    None
                },
                ..Default::default()
            })
            .collect();

        let mut annotations = std::collections::BTreeMap::new();
        if spec.mode == ExposureMode::LoadBalancer {
            if let Some(pool) = &spec.metallb_pool {
                annotations.insert("metallb.io/address-pool".to_string(), pool.clone());
            }
        }

        Service {
            metadata: ObjectMeta {
                name: Some(service_name(vm_name)),
                namespace: Some(namespace.to_string()),
                labels: Some(std::collections::BTreeMap::from([
                    ("managed-by".to_string(), "ragnarok".to_string()),
                    ("ragnarok.zyvor.dev/vm".to_string(), vm_name.to_string()),
                    (
                        "ragnarok.zyvor.dev/component".to_string(),
                        "vm-exposure".to_string(),
                    ),
                ])),
                annotations: if annotations.is_empty() {
                    None
                } else {
                    Some(annotations)
                },
                owner_references: Some(vec![OwnerReference {
                    api_version: "kubevirt.io/v1".to_string(),
                    kind: "VirtualMachine".to_string(),
                    name: vm_name.to_string(),
                    uid: vm_uid.to_string(),
                    controller: Some(true),
                    block_owner_deletion: Some(true),
                }]),
                ..Default::default()
            },
            spec: Some(ServiceSpec {
                type_: Some(
                    match spec.mode {
                        ExposureMode::NodePort => "NodePort",
                        ExposureMode::LoadBalancer => "LoadBalancer",
                    }
                    .to_string(),
                ),
                selector: Some(std::collections::BTreeMap::from([(
                    "kubevirt.io/domain".to_string(),
                    vm_name.to_string(),
                )])),
                ports: Some(ports),
                ..Default::default()
            }),
            status: None,
        }
    }

    /// Patches the VM's default masquerade interface's `ports` list to match `spec` (or
    /// clears it when `spec` is `None`), so KubeVirt actually forwards the traffic the new
    /// Service routes at the pod. Get-mutate-replace, same pattern as
    /// `network_service::attach_network`.
    async fn patch_vm_interface_ports(
        client: Client,
        namespace: &str,
        vm_name: &str,
        spec: Option<&VmExposureSpec>,
    ) -> Result<String> {
        let mut vm = virt::get_vm(client.clone(), namespace, vm_name).await?;
        let vm_uid = vm.metadata.uid.clone().unwrap_or_default();

        let ports = spec.map(|s| {
            s.ports
                .iter()
                .map(|p| virt::InterfacePort {
                    name: Some(p.name.clone()),
                    port: p.target_port.unwrap_or(p.port),
                    protocol: p.protocol.to_uppercase(),
                })
                .collect::<Vec<_>>()
        });

        if let Some(interfaces) = vm.spec.template.spec.domain.devices.interfaces.as_mut() {
            for iface in interfaces.iter_mut() {
                if iface.name == "default" && iface.masquerade.is_some() {
                    iface.ports = ports.clone();
                }
            }
        }

        let api: Api<virt::VirtualMachine> = Api::namespaced(client, namespace);
        api.replace(vm_name, &PostParams::default(), &vm)
            .await
            .map_err(|e| {
                if let kube::Error::Api(ref ae) = e {
                    if ae.code == 409 {
                        return AppError::Conflict(
                            "VM was modified concurrently while updating exposure ports. Please retry."
                                .to_string(),
                        );
                    }
                }
                AppError::from(e)
            })?;
        Ok(vm_uid)
    }

    pub async fn put_exposure(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
        spec: VmExposureSpec,
        requested_by: &str,
    ) -> Result<VmExposureStatus> {
        Self::validate_spec(&spec)?;
        let client = self.client(cluster_id).await?;

        // uid is needed for the Service's owner reference; the same get-mutate-replace call
        // that sets the masquerade interface ports already fetches (and returns) it.
        let vm_uid = Self::patch_vm_interface_ports(client.clone(), namespace, vm_name, Some(&spec)).await?;

        let svc = Self::build_service(vm_name, namespace, &vm_uid, &spec);
        let api: Api<Service> = Api::namespaced(client, namespace);
        api.patch(
            &service_name(vm_name),
            &PatchParams::apply("ragnarok").force(),
            &Patch::Apply(&svc),
        )
        .await
        .map_err(AppError::from)?;

        let ports_json = serde_json::to_string(&spec.ports)
            .map_err(|e| AppError::Internal(format!("Failed to serialize exposure ports: {e}")))?;
        let now = chrono::Utc::now().to_rfc3339();
        let mode_str = match spec.mode {
            ExposureMode::NodePort => "nodeport",
            ExposureMode::LoadBalancer => "loadbalancer",
        };
        sqlx::query(
            "INSERT INTO vm_exposures (vm_namespace, vm_name, mode, ports, metallb_pool, service_name, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (vm_namespace, vm_name) DO UPDATE SET
                mode = excluded.mode, ports = excluded.ports, metallb_pool = excluded.metallb_pool,
                service_name = excluded.service_name, updated_at = excluded.updated_at",
        )
        .bind(namespace)
        .bind(vm_name)
        .bind(mode_str)
        .bind(&ports_json)
        .bind(&spec.metallb_pool)
        .bind(service_name(vm_name))
        .bind(requested_by)
        .bind(&now)
        .bind(&now)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to persist exposure: {e}")))?;

        self.get_exposure(cluster_id, namespace, vm_name)
            .await?
            .ok_or_else(|| AppError::Internal("Exposure vanished immediately after write".to_string()))
    }

    pub async fn get_exposure(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Option<VmExposureStatus>> {
        let row = sqlx::query_as::<_, VmExposureRow>(
            "SELECT mode, ports, service_name FROM vm_exposures WHERE vm_namespace = ? AND vm_name = ?",
        )
        .bind(namespace)
        .bind(vm_name)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load exposure: {e}")))?;

        let Some(row) = row else {
            return Ok(None);
        };
        let mode = match row.mode.as_str() {
            "loadbalancer" => ExposureMode::LoadBalancer,
            _ => ExposureMode::NodePort,
        };
        let ports: Vec<ExposedPort> = serde_json::from_str(&row.ports).unwrap_or_default();

        let client = self.client(cluster_id).await?;
        let api: Api<Service> = Api::namespaced(client.clone(), namespace);
        let svc = api.get(&row.service_name).await.ok();

        let (node_ports, node_addresses, load_balancer_ip, ready) = match (&mode, &svc) {
            (ExposureMode::NodePort, Some(svc)) => {
                let node_ports = svc.spec.as_ref().and_then(|s| s.ports.as_ref()).map(|ps| {
                    ps.iter()
                        .filter_map(|p| {
                            Some(NamedNodePort {
                                name: p.name.clone().unwrap_or_default(),
                                node_port: p.node_port? as u16,
                            })
                        })
                        .collect::<Vec<_>>()
                });
                let addrs = list_node_addresses(client).await.ok();
                (node_ports, addrs, None, true)
            }
            (ExposureMode::LoadBalancer, Some(svc)) => {
                let ip = svc
                    .status
                    .as_ref()
                    .and_then(|s| s.load_balancer.as_ref())
                    .and_then(|lb| lb.ingress.as_ref())
                    .and_then(|ing| ing.first())
                    .and_then(|i| i.ip.clone().or_else(|| i.hostname.clone()));
                let ready = ip.is_some();
                (None, None, ip, ready)
            }
            (_, None) => (None, None, None, false),
        };

        Ok(Some(VmExposureStatus {
            mode,
            ports,
            service_name: row.service_name,
            node_ports,
            node_addresses,
            load_balancer_ip,
            ready,
        }))
    }

    pub async fn delete_exposure(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vm_name: &str,
    ) -> Result<()> {
        let result = sqlx::query("DELETE FROM vm_exposures WHERE vm_namespace = ? AND vm_name = ?")
            .bind(namespace)
            .bind(vm_name)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to delete exposure: {e}")))?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "No exposure configured for {namespace}/{vm_name}"
            )));
        }

        let client = self.client(cluster_id).await?;
        // Best-effort: clearing the masquerade interface ports and deleting the Service are
        // both secondary cleanup once intent (the DB row) is gone -- don't fail the request
        // over either, the VM stays perfectly usable either way.
        if let Err(e) = Self::patch_vm_interface_ports(client.clone(), namespace, vm_name, None).await {
            tracing::warn!("Failed to clear exposure ports on {namespace}/{vm_name}: {e}");
        }
        let api: Api<Service> = Api::namespaced(client, namespace);
        if let Err(e) = api.delete(&service_name(vm_name), &DeleteParams::default()).await {
            if !matches!(&e, kube::Error::Api(ae) if ae.code == 404) {
                tracing::warn!("Failed to delete exposure Service for {namespace}/{vm_name}: {e}");
            }
        }
        Ok(())
    }

    /// Removes the `vm_exposures` DB row only, without touching the cluster -- for
    /// `vm_service::delete_vm`, where the VM (and thus, via owner references, its Service)
    /// is already gone.
    pub async fn delete_vm_association(&self, vm_namespace: &str, vm_name: &str) -> Result<()> {
        sqlx::query("DELETE FROM vm_exposures WHERE vm_namespace = ? AND vm_name = ?")
            .bind(vm_namespace)
            .bind(vm_name)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to clean up VM exposure: {e}")))?;
        Ok(())
    }
}

async fn list_node_addresses(client: Client) -> Result<Vec<String>> {
    let api: Api<Node> = Api::all(client);
    let nodes = api
        .list(&kube::api::ListParams::default())
        .await
        .map_err(AppError::from)?;
    let mut out = Vec::new();
    for node in nodes.items {
        let addrs = node.status.and_then(|s| s.addresses).unwrap_or_default();
        let external = addrs.iter().find(|a| a.type_ == "ExternalIP");
        let internal = addrs.iter().find(|a| a.type_ == "InternalIP");
        if let Some(a) = external.or(internal) {
            out.push(a.address.clone());
        }
    }
    Ok(out)
}

#[derive(sqlx::FromRow)]
struct VmExposureRow {
    mode: String,
    ports: String,
    service_name: String,
}
