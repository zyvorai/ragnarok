// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Runtime pools: a name for a RuntimeClass plus a node selector.

use std::collections::BTreeMap;

use k8s_openapi::api::core::v1::Node;
use k8s_openapi::api::node::v1::RuntimeClass;
use kube::api::{Api, DeleteParams, DynamicObject, ListParams, PostParams};
use kube::discovery::ApiResource;
use kube::{Client, ResourceExt};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{AppError, Result};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePool {
    pub name: String,
    pub display_name: String,
    pub runtime_class: String,
    /// Informational only (`none`, `sev-snp`, `tdx`, ...). Nothing verifies it.
    #[serde(default = "no_tee")]
    pub tee: String,
    /// Allows `nvidia.com/gpu` requests.
    #[serde(default)]
    pub gpu: bool,
    #[serde(default)]
    pub node_selector: BTreeMap<String, String>,
}

fn no_tee() -> String {
    "none".into()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PoolEntry {
    #[serde(flatten)]
    pub pool: RuntimePool,
    /// `builtin` or `crd`.
    pub source: &'static str,
    /// `Ready`, `NoRuntimeClass` or `NoNodes`.
    pub phase: &'static str,
    pub matching_ready_nodes: usize,
}

fn pool(
    name: &str,
    display_name: &str,
    runtime_class: &str,
    tee: &str,
    gpu: bool,
    selector: &[(&str, &str)],
) -> RuntimePool {
    RuntimePool {
        name: name.into(),
        display_name: display_name.into(),
        runtime_class: runtime_class.into(),
        tee: tee.into(),
        gpu,
        node_selector: selector
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

/// Built-in pools use the RuntimeClass names that kata-deploy and the
/// Confidential Containers releases create.
pub fn builtin_pools() -> Vec<RuntimePool> {
    vec![
        pool("kata", "Kata (QEMU)", "kata-qemu", "none", false, &[]),
        pool(
            "kata-snp",
            "Kata on AMD SEV-SNP",
            "kata-qemu-snp",
            "sev-snp",
            false,
            &[("node.kubernetes.io/sev-snp", "true")],
        ),
        pool(
            "kata-tdx",
            "Kata on Intel TDX",
            "kata-qemu-tdx",
            "tdx",
            false,
            &[("feature.node.kubernetes.io/tdx", "true")],
        ),
        pool(
            "kata-gpu-snp",
            "Kata on SEV-SNP with NVIDIA GPU",
            "kata-qemu-nvidia-gpu-snp",
            "sev-snp",
            true,
            &[
                ("node.kubernetes.io/sev-snp", "true"),
                ("nvidia.com/gpu.present", "true"),
            ],
        ),
    ]
}

pub fn is_builtin(name: &str) -> bool {
    builtin_pools().iter().any(|p| p.name == name)
}

pub fn node_is_ready(node: &Node) -> bool {
    node.status
        .as_ref()
        .and_then(|s| s.conditions.as_ref())
        .is_some_and(|c| c.iter().any(|c| c.type_ == "Ready" && c.status == "True"))
}

pub fn node_matches(node: &Node, selector: &BTreeMap<String, String>) -> bool {
    selector
        .iter()
        .all(|(k, v)| node.labels().get(k) == Some(v))
}

fn crd_resource() -> ApiResource {
    ApiResource {
        group: "ragnarok.io".into(),
        version: "v1alpha1".into(),
        api_version: "ragnarok.io/v1alpha1".into(),
        kind: "RuntimePool".into(),
        plural: "runtimepools".into(),
    }
}

async fn crd_pools(client: &Client) -> Result<Vec<RuntimePool>> {
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &crd_resource());
    let list = match api.list(&ListParams::default()).await {
        Ok(l) => l,
        // The CRD is optional.
        Err(kube::Error::Api(e)) if e.code == 404 => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    Ok(list
        .items
        .into_iter()
        .filter_map(|item| {
            let name = item.name_any();
            let mut spec = item.data.get("spec")?.clone();
            let obj = spec.as_object_mut()?;
            obj.insert("name".into(), json!(name));
            obj.entry("displayName").or_insert_with(|| json!(name));
            serde_json::from_value(spec)
                .map_err(|e| tracing::warn!("ignoring RuntimePool {name}: {e}"))
                .ok()
        })
        .collect())
}

/// Built-in pools plus `RuntimePool` objects. Built-in names cannot be overridden.
pub async fn list_pools(client: &Client) -> Result<Vec<PoolEntry>> {
    let mut specs: Vec<(RuntimePool, &'static str)> = builtin_pools()
        .into_iter()
        .map(|p| (p, "builtin"))
        .collect();
    specs.extend(
        crd_pools(client)
            .await?
            .into_iter()
            .filter(|p| !is_builtin(&p.name))
            .map(|p| (p, "crd")),
    );

    let classes: Vec<RuntimeClass> = Api::<RuntimeClass>::all(client.clone())
        .list(&ListParams::default())
        .await?
        .items;
    let nodes: Vec<Node> = Api::<Node>::all(client.clone())
        .list(&ListParams::default())
        .await?
        .items;

    Ok(specs
        .into_iter()
        .map(|(pool, source)| {
            let class = classes.iter().find(|c| c.name_any() == pool.runtime_class);
            // Kubernetes merges the RuntimeClass node selector into the pod's.
            let mut selector = class
                .and_then(|c| c.scheduling.as_ref())
                .and_then(|s| s.node_selector.clone())
                .unwrap_or_default();
            selector.extend(pool.node_selector.clone());
            let ready = nodes
                .iter()
                .filter(|n| node_is_ready(n) && node_matches(n, &selector))
                .count();
            let phase = match (class, ready) {
                (None, _) => "NoRuntimeClass",
                (Some(_), 0) => "NoNodes",
                _ => "Ready",
            };
            PoolEntry {
                pool,
                source,
                phase,
                matching_ready_nodes: ready,
            }
        })
        .collect())
}

pub async fn find_pool(client: &Client, name: &str) -> Result<RuntimePool> {
    if let Some(p) = builtin_pools().into_iter().find(|p| p.name == name) {
        return Ok(p);
    }
    crd_pools(client)
        .await?
        .into_iter()
        .find(|p| p.name == name)
        .ok_or_else(|| AppError::ValidationError(format!("Unknown runtime pool '{name}'")))
}

pub async fn create_pool(client: &Client, pool: &RuntimePool) -> Result<()> {
    crate::routes::validate_k8s_name(&pool.name, "Pool name")?;
    crate::routes::validate_k8s_name(&pool.runtime_class, "RuntimeClass name")?;
    if is_builtin(&pool.name) {
        return Err(AppError::Conflict(format!(
            "'{}' is a built-in pool",
            pool.name
        )));
    }
    let ar = crd_resource();
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    let obj = DynamicObject::new(&pool.name, &ar).data(json!({
        "spec": {
            "displayName": pool.display_name,
            "runtimeClass": pool.runtime_class,
            "tee": pool.tee,
            "gpu": pool.gpu,
            "nodeSelector": pool.node_selector,
        }
    }));
    api.create(&PostParams::default(), &obj).await?;
    Ok(())
}

pub async fn delete_pool(client: &Client, name: &str) -> Result<()> {
    crate::routes::validate_k8s_name(name, "Pool name")?;
    if is_builtin(name) {
        return Err(AppError::ValidationError(format!(
            "built-in pool '{name}' cannot be deleted"
        )));
    }
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &crd_resource());
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_names_are_unique_and_protected() {
        let pools = builtin_pools();
        for p in &pools {
            assert_eq!(pools.iter().filter(|q| q.name == p.name).count(), 1);
            assert!(is_builtin(&p.name));
        }
        assert!(!is_builtin("mine"));
    }

    #[test]
    fn node_selector_must_match_every_label() {
        let mut node = Node::default();
        node.metadata.labels = Some(BTreeMap::from([("a".into(), "1".into())]));
        assert!(node_matches(&node, &BTreeMap::new()));
        assert!(node_matches(
            &node,
            &BTreeMap::from([("a".into(), "1".into())])
        ));
        assert!(!node_matches(
            &node,
            &BTreeMap::from([("b".into(), "1".into())])
        ));
    }
}
