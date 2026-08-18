// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! CRUD against the `DisposableVm` CRD (group `ephemera.zyvor.io/v1`,
//! namespaced), owned by the sibling Ephemera repo's `ephemera-kube`
//! operator — see `crates/ephemera-kube/src/crd.rs` there for the
//! authoritative spec/status shape this mirrors.
//!
//! Uses `kube::Api<DynamicObject>` + manual JSON field extraction, matching
//! `confidential::runtime_pool`'s established convention for CRDs owned by
//! another crate/repo — deliberately not a `kube::CustomResource` derive
//! against Ephemera's own type, which would tie this backend's build to
//! that sibling repo's release cadence.

use kube::api::{Api, DeleteParams, DynamicObject, ListParams, PostParams};
use kube::discovery::ApiResource;
use kube::{Client, ResourceExt};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::namespace_scope::{include_namespace, NamespaceScope};

fn disposable_vm_api_resource() -> ApiResource {
    ApiResource {
        group: "ephemera.zyvor.io".into(),
        version: "v1".into(),
        api_version: "ephemera.zyvor.io/v1".into(),
        kind: "DisposableVm".into(),
        plural: "disposablevms".into(),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisposableVmCreateRequest {
    pub name: String,
    pub namespace: String,
    /// Exact Kubernetes node name a running `ephemera-kube` instance was
    /// started with — see `EPHEMERA_CAPABLE_LABEL`-labeled nodes via
    /// `super::node_pool::list_ephemera_capable_nodes`. No scheduler picks
    /// this for you; an unmatched name just sits at `phase: Pending`.
    pub node: String,
    #[serde(default)]
    pub backend: Option<String>,
    pub image: String,
    #[serde(default)]
    pub vcpus: Option<u8>,
    #[serde(default)]
    pub memory_mib: Option<u64>,
    #[serde(default)]
    pub disk_size_gib: Option<u64>,
    #[serde(default)]
    pub network_mode: Option<String>,
    #[serde(default)]
    pub storage: Option<String>,
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisposableVmResponse {
    pub name: String,
    pub namespace: String,
    pub node: String,
    pub backend: String,
    pub image: String,
    pub vcpus: u8,
    pub memory_mib: u64,
    pub disk_size_gib: Option<u64>,
    pub network_mode: String,
    pub storage: String,
    pub ttl_seconds: Option<u64>,
    pub phase: String,
    pub vm_id: Option<String>,
    pub error: Option<String>,
    pub created_at: Option<String>,
}

fn create_request_to_crd_json(req: &DisposableVmCreateRequest) -> serde_json::Value {
    json!({
        "node": req.node,
        "backend": req.backend.clone().unwrap_or_else(|| "qemu".into()),
        "image": req.image,
        "vcpus": req.vcpus.unwrap_or(2),
        "memoryMib": req.memory_mib.unwrap_or(2048),
        "diskSizeGib": req.disk_size_gib,
        "networkMode": req.network_mode.clone().unwrap_or_else(|| "none".into()),
        "storage": req.storage.clone().unwrap_or_else(|| "default".into()),
        "ttlSeconds": req.ttl_seconds,
    })
}

fn object_to_response(obj: &DynamicObject) -> DisposableVmResponse {
    let spec = obj.data.get("spec").cloned().unwrap_or(json!({}));
    let status = obj.data.get("status").cloned().unwrap_or(json!({}));
    DisposableVmResponse {
        name: obj.name_any(),
        namespace: obj.namespace().unwrap_or_default(),
        node: spec
            .get("node")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .into(),
        backend: spec
            .get("backend")
            .and_then(|v| v.as_str())
            .unwrap_or("qemu")
            .into(),
        image: spec
            .get("image")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .into(),
        vcpus: spec.get("vcpus").and_then(|v| v.as_u64()).unwrap_or(2) as u8,
        memory_mib: spec
            .get("memoryMib")
            .and_then(|v| v.as_u64())
            .unwrap_or(2048),
        disk_size_gib: spec.get("diskSizeGib").and_then(|v| v.as_u64()),
        network_mode: spec
            .get("networkMode")
            .and_then(|v| v.as_str())
            .unwrap_or("none")
            .into(),
        storage: spec
            .get("storage")
            .and_then(|v| v.as_str())
            .unwrap_or("default")
            .into(),
        ttl_seconds: spec.get("ttlSeconds").and_then(|v| v.as_u64()),
        phase: status
            .get("phase")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .into(),
        vm_id: status
            .get("vmId")
            .and_then(|v| v.as_str())
            .map(String::from),
        error: status
            .get("error")
            .and_then(|v| v.as_str())
            .map(String::from),
        created_at: obj
            .metadata
            .creation_timestamp
            .as_ref()
            .map(|t| crate::kube::jiff_compat::jiff_to_rfc3339(&t.0)),
    }
}

pub fn validate_name(name: &str) -> Result<(), anyhow::Error> {
    let ok = !name.is_empty()
        && name.len() <= 63
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-');
    if ok {
        Ok(())
    } else {
        anyhow::bail!("'{name}' must be lowercase alphanumeric with hyphens, 1-63 chars")
    }
}

pub async fn create_disposable_vm(
    client: Client,
    req: DisposableVmCreateRequest,
) -> Result<DisposableVmResponse, anyhow::Error> {
    validate_name(&req.name)?;
    validate_name(&req.namespace)?;
    if req.node.trim().is_empty() {
        anyhow::bail!(
            "node must be set — Ephemera has no scheduler, pick one from GET /ephemera/nodes"
        );
    }
    if req.image.trim().is_empty() {
        anyhow::bail!("image must be set");
    }

    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::namespaced_with(client, &req.namespace, &ar);
    let mut obj = DynamicObject::new(&req.name, &ar);
    obj.data = json!({
        "apiVersion": "ephemera.zyvor.io/v1",
        "kind": "DisposableVm",
        "metadata": { "name": req.name, "namespace": req.namespace },
        "spec": create_request_to_crd_json(&req),
    });
    let created = api.create(&PostParams::default(), &obj).await?;
    Ok(object_to_response(&created))
}

pub async fn get_disposable_vm(
    client: Client,
    namespace: &str,
    name: &str,
) -> Result<DisposableVmResponse, anyhow::Error> {
    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::namespaced_with(client, namespace, &ar);
    let obj = api.get(name).await?;
    Ok(object_to_response(&obj))
}

/// Deletion is finalizer-gated by the `ephemera-kube` operator — the
/// object stays present with a `deletionTimestamp` (still returned by
/// GET/list as whatever `phase` it was last in) until the underlying VM is
/// actually torn down. Callers should poll rather than assume delete =
/// gone immediately.
pub async fn delete_disposable_vm(
    client: Client,
    namespace: &str,
    name: &str,
) -> Result<(), anyhow::Error> {
    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::namespaced_with(client, namespace, &ar);
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}

async fn list_disposable_vms_in(
    client: &Client,
    namespace: &str,
) -> Result<Vec<DynamicObject>, kube::Error> {
    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::namespaced_with(client.clone(), namespace, &ar);
    match api.list(&ListParams::default()).await {
        Ok(l) => Ok(l.items),
        Err(kube::Error::Api(e)) if e.code == 404 => Ok(vec![]),
        Err(e) => Err(e),
    }
}

async fn list_disposable_vms_all(client: &Client) -> Result<Vec<DynamicObject>, kube::Error> {
    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    match api.list(&ListParams::default()).await {
        Ok(l) => Ok(l.items),
        Err(kube::Error::Api(e)) if e.code == 404 => Ok(vec![]),
        Err(e) => Err(e),
    }
}

/// Whether the `DisposableVm` CRD is actually registered on this cluster — i.e. whether the
/// sibling Ephemera repo's `ephemera-kube` operator has been installed. `list_disposable_vms_*`
/// deliberately swallow a 404 into an empty list (so a genuinely-empty fleet renders cleanly),
/// which makes "operator not installed" and "operator installed, zero VMs" indistinguishable
/// from the list response alone. This does the one call whose 404 is meaningful: any other
/// outcome (200, or an error we can't attribute to a missing resource type, e.g. RBAC) is
/// treated as "available" so we never show a false "not installed" banner over a real permission
/// or connectivity issue.
pub async fn disposable_vm_crd_available(client: &Client) -> bool {
    let ar = disposable_vm_api_resource();
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    !matches!(
        api.list(&ListParams::default().limit(1)).await,
        Err(kube::Error::Api(e)) if e.code == 404
    )
}

/// Namespace-scoped listing, matching `kube::scoped_list`'s pattern for
/// KubeVirt VMs — Ephemera VMs go through the same namespace ACL as
/// everything else rather than being an admin-only surface. No response
/// cache (unlike `runtime_pool`'s 15s cache for rarely-changing admin
/// config): these are ephemeral/TTL-bound and phase changes fast, so a
/// stale cache would actively mislead.
pub async fn list_disposable_vms_scoped(
    client: Client,
    scope: &NamespaceScope,
) -> Result<Vec<DisposableVmResponse>, kube::Error> {
    let items = match scope {
        NamespaceScope::ClusterWide => list_disposable_vms_all(&client)
            .await?
            .into_iter()
            .filter(|o| {
                o.namespace()
                    .as_deref()
                    .map(|ns| include_namespace(ns, scope))
                    .unwrap_or(true)
            })
            .collect(),
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                all.extend(list_disposable_vms_in(&client, ns).await?);
            }
            all
        }
    };
    Ok(items.iter().map(object_to_response).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request_defaults() {
        let req = DisposableVmCreateRequest {
            name: "ci-runner-1".into(),
            namespace: "ephemera-vms".into(),
            node: "worker-3".into(),
            backend: None,
            image: "/var/lib/ephemera/images/ubuntu.qcow2".into(),
            vcpus: None,
            memory_mib: None,
            disk_size_gib: None,
            network_mode: None,
            storage: None,
            ttl_seconds: Some(3600),
        };
        let crd = create_request_to_crd_json(&req);
        assert_eq!(crd["backend"], "qemu");
        assert_eq!(crd["vcpus"], 2);
        assert_eq!(crd["memoryMib"], 2048);
        assert_eq!(crd["networkMode"], "none");
        assert_eq!(crd["storage"], "default");
        assert_eq!(crd["ttlSeconds"], 3600);
    }

    #[test]
    fn name_validation() {
        assert!(validate_name("ci-runner-1").is_ok());
        assert!(validate_name("Bad_Name").is_err());
        assert!(validate_name("").is_err());
        assert!(validate_name("-leading-hyphen").is_err());
    }
}
