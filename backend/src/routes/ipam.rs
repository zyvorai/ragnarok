// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! IP address visibility: VMIs (KubeVirt), Services (ClusterIP), optional MetalLB pools.
use axum::{
    extract::{Query, State},
    response::Json,
    Extension,
};
use k8s_openapi::api::core::v1::Service;
use kube::api::{Api, ApiResource, DynamicObject, GroupVersionKind, ListParams};
use serde::Serialize;

use crate::error::AppError;
use crate::kube::create_client;
use crate::kube::virt::VirtualMachineInstance;
use crate::routes::namespace_scope_from_query;
use crate::services::auth_service::Claims;
use crate::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct VmiIpAllocation {
    pub vm_name: String,
    pub namespace: String,
    pub interface_name: String,
    pub ip_address: String,
    pub mac: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceIpAllocation {
    pub name: String,
    pub namespace: String,
    pub cluster_ip: String,
    pub service_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetalLbPoolRow {
    pub name: String,
    pub namespace: String,
    pub auto_assign: Option<bool>,
    pub addresses: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct IpamQuery {
    pub namespace: Option<String>,
}

/// KubeVirt VMI interface IPs (primary IPAM signal for user VMs).
pub async fn list_vmi_ip_allocations(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<IpamQuery>,
) -> Result<Json<Vec<VmiIpAllocation>>, AppError> {
    let scope = namespace_scope_from_query(
        &claims,
        &state.config.default_namespace,
        q.namespace.as_deref(),
    )?;

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let vmis = crate::kube::scoped_list::list_vmis(client, &scope).await?;

    let mut out = Vec::new();
    for vmi in vmis {
        let vm_name = vmi.metadata.name.clone().unwrap_or_default();
        let namespace = vmi
            .metadata
            .namespace
            .clone()
            .unwrap_or_else(|| "default".to_string());
        if let Some(ref st) = vmi.status {
            if let Some(ref ifaces) = st.interfaces {
                for i in ifaces {
                    if let Some(ip) = &i.ip_address {
                        if !ip.is_empty() {
                            out.push(VmiIpAllocation {
                                vm_name: vm_name.clone(),
                                namespace: namespace.clone(),
                                interface_name: i.name.clone(),
                                ip_address: ip.clone(),
                                mac: None,
                            });
                        }
                    }
                }
            }
        }
    }

    Ok(Json(out))
}

/// ClusterIP / Headless summary for Services in a namespace.
pub async fn list_service_cluster_ips(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<IpamQuery>,
) -> Result<Json<Vec<ServiceIpAllocation>>, AppError> {
    let scope = namespace_scope_from_query(
        &claims,
        &state.config.default_namespace,
        q.namespace.as_deref(),
    )?;

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let services = crate::kube::scoped_list::list_services(client, &scope).await?;

    let mut out = Vec::new();
    for s in services {
        let name = s.metadata.name.clone().unwrap_or_default();
        let namespace = s
            .metadata
            .namespace
            .clone()
            .unwrap_or_else(|| "default".to_string());
        let spec = s.spec.as_ref();
        let cluster_ip = spec
            .and_then(|sp| sp.cluster_ip.as_ref())
            .cloned()
            .unwrap_or_default();
        let stype = spec
            .and_then(|sp| sp.type_.as_ref())
            .map(|t| format!("{:?}", t))
            .unwrap_or_else(|| "Unknown".to_string());
        if !cluster_ip.is_empty() && cluster_ip != "None" {
            out.push(ServiceIpAllocation {
                name,
                namespace,
                cluster_ip,
                service_type: stype,
            });
        }
    }

    Ok(Json(out))
}

/// Best-effort MetalLB IPAddressPool listing (v1beta1). Empty if CRD absent.
pub async fn list_metallb_ip_pools(
    State(_state): State<AppState>,
    Query(q): Query<IpamQuery>,
) -> Result<Json<Vec<MetalLbPoolRow>>, AppError> {
    let ns = q
        .namespace
        .clone()
        .unwrap_or_else(|| "metallb-system".to_string());
    crate::routes::validate_k8s_name(&ns, "Namespace")?;

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;

    let gvk = GroupVersionKind::gvk("metallb.io", "v1beta1", "IPAddressPool");
    let ar = ApiResource::from_gvk_with_plural(&gvk, "ipaddresspools");
    let api: Api<DynamicObject> = Api::namespaced_with(client, &ns, &ar);

    let list = match api.list(&ListParams::default().limit(200)).await {
        Ok(l) => l,
        Err(e) => {
            tracing::debug!("MetalLB IPAddressPool list skipped: {}", e);
            return Ok(Json(vec![]));
        }
    };

    let mut out = Vec::new();
    for obj in list.items {
        let name = obj.metadata.name.clone().unwrap_or_default();
        let namespace = obj.metadata.namespace.clone().unwrap_or_else(|| ns.clone());
        let data = serde_json::to_value(&obj).unwrap_or(serde_json::json!({}));
        let auto_assign = data.pointer("/spec/autoAssign").and_then(|v| v.as_bool());
        let addresses = data
            .pointer("/spec/addresses")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            });
        out.push(MetalLbPoolRow {
            name,
            namespace,
            auto_assign,
            addresses: addresses.filter(|s| !s.is_empty()),
        });
    }

    Ok(Json(out))
}
