// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Kata confidential GPU workload pod builder.

use k8s_openapi::api::core::v1::{
    Container, Pod, PodSpec, ResourceRequirements, SecurityContext,
};
use k8s_openapi::apimachinery::pkg::api::resource::Quantity;
use kube::api::{Api, DeleteParams, PostParams};
use kube::Client;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::runtime_pool::{find_pool, list_runtime_pools, apply_runtime_labels, RuntimePoolSpec};
use super::security_profile::resolve_profile;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataWorkloadRequest {
    pub name: String,
    pub namespace: String,
    pub image: String,
    pub runtime_pool_ref: String,
    pub security_profile: Option<String>,
    pub command: Option<Vec<String>>,
    pub gpu_count: Option<u32>,
    pub cpu_limit: Option<String>,
    pub memory_limit: Option<String>,
    /// Kata pod annotations (e.g. io.katacontainers.config.*)
    #[serde(default)]
    pub annotations: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KataWorkloadResponse {
    pub name: String,
    pub namespace: String,
    pub runtime_class: String,
    pub pool: String,
}

pub async fn create_kata_workload(
    client: Client,
    req: KataWorkloadRequest,
) -> Result<KataWorkloadResponse, anyhow::Error> {
    let pools = list_runtime_pools(Some(client.clone())).await;
    let pool = find_pool(&pools, &req.runtime_pool_ref)
        .ok_or_else(|| anyhow::anyhow!("Unknown runtime pool '{}'", req.runtime_pool_ref))?;

    super::sovereign::enforce_pool_region(pool)
        .map_err(|e| anyhow::anyhow!(e))?;

    if !pool.workload_kind.contains("kata") && pool.workload_kind != "both" {
        anyhow::bail!("pool '{}' does not allow kata workloads", pool.name);
    }

    let profile = req
        .security_profile
        .as_deref()
        .or_else(|| pool.security_profiles.first().map(|s| s.as_str()))
        .unwrap_or("standard-confidential");

    let pod = build_pod(&req, pool, profile)?;
    let api: Api<Pod> = Api::namespaced(client, &req.namespace);
    api.create(&PostParams::default(), &pod).await?;

    Ok(KataWorkloadResponse {
        name: req.name,
        namespace: req.namespace,
        runtime_class: pool.runtime_class.clone(),
        pool: pool.name.clone(),
    })
}

fn build_pod(
    req: &KataWorkloadRequest,
    pool: &RuntimePoolSpec,
    profile: &str,
) -> Result<Pod, anyhow::Error> {
    let mut label_map = serde_json::Map::new();
    apply_runtime_labels(&mut label_map, pool, profile);
    let mut k8s_labels: BTreeMap<String, String> = label_map
        .into_iter()
        .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
        .collect();
    k8s_labels.insert("app".into(), req.name.clone());
    k8s_labels.insert(
        super::kata_inventory::KATA_POD_LABEL.into(),
        "true".into(),
    );

    let mut limits = BTreeMap::new();
    if let Some(ref g) = req.gpu_count {
        if *g > 0 {
            limits.insert("nvidia.com/gpu".into(), Quantity(format!("{g}")));
        }
    }
    if let Some(ref c) = req.cpu_limit {
        limits.insert("cpu".into(), Quantity(c.clone()));
    }
    if let Some(ref m) = req.memory_limit {
        limits.insert("memory".into(), Quantity(m.clone()));
    }

    let container = Container {
        name: "workload".into(),
        image: Some(req.image.clone()),
        command: req.command.clone(),
        resources: Some(ResourceRequirements {
            limits: if limits.is_empty() {
                None
            } else {
                Some(limits)
            },
            ..Default::default()
        }),
        security_context: Some(SecurityContext {
            privileged: Some(false),
            ..Default::default()
        }),
        ..Default::default()
    };

    let _resolved = resolve_profile(profile, pool);
    let runtime_class = pool.runtime_class.clone();

    Ok(Pod {
        metadata: kube::api::ObjectMeta {
            name: Some(req.name.clone()),
            namespace: Some(req.namespace.clone()),
            labels: Some(k8s_labels),
            annotations: req.annotations.clone(),
            ..Default::default()
        },
        spec: Some(PodSpec {
            runtime_class_name: Some(runtime_class.clone()),
            containers: vec![container],
            restart_policy: Some("Never".into()),
            node_selector: Some(pool.node_selector.clone()),
            ..Default::default()
        }),
        status: None,
    })
}

pub async fn delete_kata_workload(
    client: Client,
    namespace: &str,
    name: &str,
) -> Result<(), anyhow::Error> {
    let api: Api<Pod> = Api::namespaced(client, namespace);
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}
