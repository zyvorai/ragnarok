// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! RuntimePool inventory — cluster CRDs + built-in defaults.

use k8s_openapi::api::core::v1::Node;
use kube::api::{Api, ListParams};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePoolSpec {
    pub name: String,
    pub display_name: String,
    pub tee: String,
    pub runtime_class: String,
    pub workload_kind: String,
    pub region: Option<String>,
    pub tenant_refs: Vec<String>,
    pub gpu: bool,
    pub firmware_policy: String,
    pub security_profiles: Vec<String>,
    pub node_selector: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePoolStatus {
    pub phase: String,
    pub node_count: u32,
    pub ready_nodes: u32,
    pub message: Option<String>,
    pub nodes: Vec<RuntimePoolNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePoolNode {
    pub name: String,
    pub ready: bool,
    pub labels: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePoolEntry {
    pub spec: RuntimePoolSpec,
    pub status: RuntimePoolStatus,
    pub source: String,
}

fn builtin_pools() -> Vec<RuntimePoolSpec> {
    vec![
        RuntimePoolSpec {
            name: "pool-sovereign-high-snp".into(),
            display_name: "Sovereign high · SEV-SNP".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-clh-snp".into(),
            workload_kind: "both".into(),
            region: Some("default".into()),
            tenant_refs: vec![],
            gpu: false,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec!["sovereign-high".into()],
            node_selector: [("node.kubernetes.io/sev-snp".into(), "true".into())]
                .into_iter()
                .collect(),
        },
        RuntimePoolSpec {
            name: "pool-standard-confidential-snp".into(),
            display_name: "Standard confidential · SEV-SNP".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-clh-snp".into(),
            workload_kind: "both".into(),
            region: None,
            tenant_refs: vec![],
            gpu: false,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec!["standard-confidential".into()],
            node_selector: [("node.kubernetes.io/sev-snp".into(), "true".into())]
                .into_iter()
                .collect(),
        },
        RuntimePoolSpec {
            name: "pool-sandbox-kata".into(),
            display_name: "Sandbox · Kata".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-clh-snp".into(),
            workload_kind: "kata".into(),
            region: None,
            tenant_refs: vec![],
            gpu: false,
            firmware_policy: "any".into(),
            security_profiles: vec!["sandbox".into()],
            node_selector: std::collections::BTreeMap::new(),
        },
        RuntimePoolSpec {
            name: "pool-ai-gpu-snp".into(),
            display_name: "Confidential AI · GPU · SEV-SNP".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-clh-gpu-snp".into(),
            workload_kind: "kata".into(),
            region: None,
            tenant_refs: vec![],
            gpu: true,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec!["sovereign-high".into(), "standard-confidential".into()],
            node_selector: [
                ("node.kubernetes.io/sev-snp".into(), "true".into()),
                ("nvidia.com/gpu.present".into(), "true".into()),
            ]
            .into_iter()
            .collect(),
        },
    ]
}

struct PoolListCache {
    fetched_at: Instant,
    entries: Vec<RuntimePoolEntry>,
}

static POOL_CACHE: Mutex<Option<PoolListCache>> = Mutex::new(None);

fn pool_cache_ttl() -> Duration {
    let secs = std::env::var("RAGNAROK_POOL_CACHE_TTL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(15);
    Duration::from_secs(secs.max(1))
}

pub async fn list_runtime_pools(client: Option<Client>) -> Vec<RuntimePoolEntry> {
    if client.is_some() {
        if let Ok(guard) = POOL_CACHE.lock() {
            if let Some(ref c) = *guard {
                if c.fetched_at.elapsed() < pool_cache_ttl() {
                    return c.entries.clone();
                }
            }
        }
    }

    let entries = list_runtime_pools_uncached(client).await;

    if entries
        .iter()
        .any(|e| e.source == "cluster" || e.source == "crd")
    {
        if let Ok(mut guard) = POOL_CACHE.lock() {
            *guard = Some(PoolListCache {
                fetched_at: Instant::now(),
                entries: entries.clone(),
            });
        }
    }
    entries
}

async fn list_runtime_pools_uncached(client: Option<Client>) -> Vec<RuntimePoolEntry> {
    let mut specs = builtin_pools();
    let has_client = client.is_some();
    let mut crd_rows: Vec<CrdPoolRow> = Vec::new();
    if let Some(ref c) = client {
        if let Ok(from_crd) = fetch_crd_pool_rows(c).await {
            for row in from_crd {
                if !specs.iter().any(|s| s.name == row.spec.name) {
                    specs.push(row.spec.clone());
                }
                crd_rows.push(row);
            }
        }
    }

    let nodes = if let Some(ref c) = client {
        list_nodes(c).await.unwrap_or_default()
    } else {
        vec![]
    };

    specs
        .into_iter()
        .map(|spec| {
            let crd_status = crd_rows
                .iter()
                .find(|r| r.spec.name == spec.name)
                .and_then(|r| r.status.clone());
            let computed = compute_status(&spec, &nodes);
            let status = match crd_status {
                Some(crd) => merge_pool_status(crd, &computed),
                None => computed,
            };
            let source = if crd_rows.iter().any(|r| r.spec.name == spec.name) {
                "crd"
            } else if has_client {
                "cluster"
            } else {
                "builtin"
            };
            RuntimePoolEntry {
                spec,
                status,
                source: source.into(),
            }
        })
        .collect()
}

pub fn find_pool<'a>(pools: &'a [RuntimePoolEntry], name: &str) -> Option<&'a RuntimePoolSpec> {
    pools.iter().find(|p| p.spec.name == name).map(|p| &p.spec)
}

pub fn pool_for_profile<'a>(
    pools: &'a [RuntimePoolEntry],
    profile: &str,
) -> Option<&'a RuntimePoolSpec> {
    pools
        .iter()
        .find(|p| p.spec.security_profiles.iter().any(|s| s == profile))
        .map(|p| &p.spec)
        .or_else(|| {
            super::security_profile::SecurityProfileId::parse(profile)
                .and_then(|id| find_pool(pools, id.default_pool_name()))
        })
}

async fn list_nodes(client: &Client) -> Result<Vec<Node>, kube::Error> {
    let api: Api<Node> = Api::all(client.clone());
    Ok(api.list(&ListParams::default()).await?.items)
}

fn node_matches_selector(
    node: &Node,
    selector: &std::collections::BTreeMap<String, String>,
) -> bool {
    if selector.is_empty() {
        return true;
    }
    let labels = node.metadata.labels.as_ref();
    selector.iter().all(|(k, v)| {
        labels
            .and_then(|l| l.get(k))
            .map(|lv| lv == v)
            .unwrap_or(false)
    })
}

fn compute_status(spec: &RuntimePoolSpec, nodes: &[Node]) -> RuntimePoolStatus {
    let mut members = Vec::new();
    let mut ready = 0u32;
    for node in nodes {
        if !node_matches_selector(node, &spec.node_selector) {
            continue;
        }
        let name = node.metadata.name.clone().unwrap_or_default();
        let is_ready = node
            .status
            .as_ref()
            .and_then(|s| s.conditions.as_ref())
            .map(|conds| {
                conds
                    .iter()
                    .any(|c| c.type_ == "Ready" && c.status == "True")
            })
            .unwrap_or(false);
        if is_ready {
            ready += 1;
        }
        members.push(RuntimePoolNode {
            name,
            ready: is_ready,
            labels: node
                .metadata
                .labels
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect(),
        });
    }
    let count = members.len() as u32;
    let phase = if count == 0 {
        "NoCapacity"
    } else if ready == 0 {
        "Degraded"
    } else {
        "Ready"
    };
    RuntimePoolStatus {
        phase: phase.into(),
        node_count: count,
        ready_nodes: ready,
        message: None,
        nodes: members,
    }
}

#[derive(Debug, Clone)]
struct CrdPoolRow {
    spec: RuntimePoolSpec,
    status: Option<RuntimePoolStatus>,
}

#[allow(dead_code)]
async fn fetch_crd_pools(client: &Client) -> Result<Vec<RuntimePoolSpec>, kube::Error> {
    Ok(fetch_crd_pool_rows(client)
        .await?
        .into_iter()
        .map(|r| r.spec)
        .collect())
}

async fn fetch_crd_pool_rows(client: &Client) -> Result<Vec<CrdPoolRow>, kube::Error> {
    use kube::api::DynamicObject;
    use kube::discovery::ApiResource;
    use kube::ResourceExt;

    let ar = ApiResource {
        group: "ragnarok.io".into(),
        version: "v1alpha1".into(),
        api_version: "ragnarok.io/v1alpha1".into(),
        kind: "RuntimePool".into(),
        plural: "runtimepools".into(),
    };
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    let list = match api.list(&ListParams::default()).await {
        Ok(l) => l,
        Err(kube::Error::Api(e)) if e.code == 404 => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for item in list.items {
        let name = item.name_any();
        let spec_obj = item.data.get("spec").cloned().unwrap_or(json!({}));
        let status_obj = item.data.get("status").cloned();
        let display_name = spec_obj
            .get("displayName")
            .and_then(|v| v.as_str())
            .unwrap_or(&name)
            .to_string();
        let tee = spec_obj
            .get("tee")
            .and_then(|v| v.as_str())
            .unwrap_or("sev-snp")
            .to_string();
        let runtime_class = spec_obj
            .get("runtimeClass")
            .and_then(|v| v.as_str())
            .unwrap_or("kata-clh-snp")
            .to_string();
        let workload_kind = spec_obj
            .get("workloadKind")
            .and_then(|v| v.as_str())
            .unwrap_or("both")
            .to_string();
        let region = spec_obj
            .get("region")
            .and_then(|v| v.as_str())
            .map(String::from);
        let gpu = spec_obj
            .get("gpu")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let firmware_policy = spec_obj
            .get("firmwarePolicy")
            .and_then(|v| v.as_str())
            .unwrap_or("measured-boot")
            .to_string();
        let tenant_refs: Vec<String> = spec_obj
            .get("tenantRefs")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let security_profiles: Vec<String> = spec_obj
            .get("securityProfiles")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let node_selector: std::collections::BTreeMap<String, String> = spec_obj
            .get("nodeSelector")
            .and_then(|v| v.as_object())
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let spec = RuntimePoolSpec {
            name: name.clone(),
            display_name,
            tee,
            runtime_class,
            workload_kind,
            region,
            tenant_refs,
            gpu,
            firmware_policy,
            security_profiles,
            node_selector,
        };
        let status = status_obj.map(|s| crd_status_from_json(&s, &name));
        out.push(CrdPoolRow { spec, status });
    }
    Ok(out)
}

fn crd_status_from_json(status: &serde_json::Value, _name: &str) -> RuntimePoolStatus {
    let phase = status
        .get("phase")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_string();
    let node_count = status
        .get("nodeCount")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let ready_nodes = status
        .get("readyNodes")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let message = status
        .get("message")
        .and_then(|v| v.as_str())
        .map(String::from);
    RuntimePoolStatus {
        phase,
        node_count,
        ready_nodes,
        message,
        nodes: vec![],
    }
}

/// Prefer operator CRD counts/phase; fill node list from live cluster inventory when empty.
fn merge_pool_status(crd: RuntimePoolStatus, computed: &RuntimePoolStatus) -> RuntimePoolStatus {
    RuntimePoolStatus {
        phase: crd.phase,
        node_count: if crd.node_count > 0 {
            crd.node_count
        } else {
            computed.node_count
        },
        ready_nodes: if crd.ready_nodes > 0 {
            crd.ready_nodes
        } else {
            computed.ready_nodes
        },
        message: crd.message.clone().or_else(|| computed.message.clone()),
        nodes: if crd.nodes.is_empty() {
            computed.nodes.clone()
        } else {
            crd.nodes
        },
    }
}

const BUILTIN_POOL_NAMES: &[&str] = &[
    "pool-sovereign-high-snp",
    "pool-standard-confidential-snp",
    "pool-sandbox-kata",
    "pool-ai-gpu-snp",
];

pub fn validate_pool_spec(spec: &RuntimePoolSpec) -> Result<(), String> {
    if spec.name.is_empty()
        || !spec
            .name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err("pool name must be non-empty alphanumeric with hyphens".into());
    }
    for p in &spec.security_profiles {
        if crate::confidential::security_profile::SecurityProfileId::parse(p).is_none() {
            return Err(format!("unknown security profile '{p}'"));
        }
    }
    for k in spec.node_selector.keys() {
        let known = k.starts_with("node.kubernetes.io/")
            || k.starts_with("intel.feature.node.kubernetes.io/")
            || k.starts_with("feature.node.kubernetes.io/")
            || k.starts_with("nvidia.com/")
            || k.starts_with("ragnarok.");
        if !known {
            return Err(format!(
                "nodeSelector key '{k}' is not a recognized TEE/GPU label"
            ));
        }
    }
    Ok(())
}

fn runtime_pool_api_resource() -> kube::discovery::ApiResource {
    kube::discovery::ApiResource {
        group: "ragnarok.io".into(),
        version: "v1alpha1".into(),
        api_version: "ragnarok.io/v1alpha1".into(),
        kind: "RuntimePool".into(),
        plural: "runtimepools".into(),
    }
}

fn spec_to_crd_json(spec: &RuntimePoolSpec) -> serde_json::Value {
    json!({
        "displayName": spec.display_name,
        "tee": spec.tee,
        "runtimeClass": spec.runtime_class,
        "workloadKind": spec.workload_kind,
        "region": spec.region,
        "tenantRefs": spec.tenant_refs,
        "gpu": spec.gpu,
        "firmwarePolicy": spec.firmware_policy,
        "securityProfiles": spec.security_profiles,
        "nodeSelector": spec.node_selector,
    })
}

pub async fn create_runtime_pool_crd(client: &Client, spec: RuntimePoolSpec) -> Result<(), String> {
    use kube::api::DynamicObject;
    use kube::api::PostParams;

    validate_pool_spec(&spec)?;

    let ar = runtime_pool_api_resource();
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    let mut obj = DynamicObject::new(&spec.name, &ar);
    obj.data = json!({
        "apiVersion": "ragnarok.io/v1alpha1",
        "kind": "RuntimePool",
        "metadata": { "name": spec.name },
        "spec": spec_to_crd_json(&spec)
    });
    api.create(&PostParams::default(), &obj)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn delete_runtime_pool_crd(client: &Client, name: &str) -> Result<(), String> {
    use kube::api::DeleteParams;
    use kube::api::DynamicObject;

    if BUILTIN_POOL_NAMES.contains(&name) {
        return Err(format!("builtin pool '{name}' cannot be deleted"));
    }
    let ar = runtime_pool_api_resource();
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    api.delete(name, &DeleteParams::default())
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn apply_runtime_labels(
    labels: &mut serde_json::Map<String, serde_json::Value>,
    pool: &RuntimePoolSpec,
    profile: &str,
) {
    labels.insert("ragnarok.zyvor.dev/security-profile".into(), json!(profile));
    labels.insert("ragnarok.zyvor.dev/runtime-pool".into(), json!(pool.name));
    labels.insert(
        "ragnarok.zyvor.dev/runtime-class".into(),
        json!(pool.runtime_class),
    );
    labels.insert("ragnarok.zyvor.dev/runtime-tee".into(), json!(pool.tee));
}
