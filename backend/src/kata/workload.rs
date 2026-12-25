// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Creating, listing and deleting Kata pods.

use std::collections::BTreeMap;

use k8s_openapi::api::core::v1::{
    Container, ContainerPort, EnvVar, Pod, PodSpec, ResourceRequirements, SecurityContext,
};
use k8s_openapi::apimachinery::pkg::api::resource::Quantity;
use kube::api::{Api, DeleteParams, ListParams, PostParams};
use kube::{Client, ResourceExt};
use serde::{Deserialize, Serialize};

use super::pools::{find_pool, RuntimePool};
use super::{KATA_POD_LABEL, KATA_POOL_LABEL};
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerPortSpec {
    pub container_port: u16,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerSpec {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub env: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub ports: Option<Vec<ContainerPortSpec>>,
    #[serde(default)]
    pub command: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkloadRequest {
    pub name: String,
    pub namespace: String,
    pub runtime_pool_ref: String,
    /// Image of the single container. Ignored when `containers` is given.
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub command: Option<Vec<String>>,
    #[serde(default)]
    pub containers: Option<Vec<ContainerSpec>>,
    /// Applied to the first container.
    #[serde(default)]
    pub gpu_count: Option<u32>,
    #[serde(default)]
    pub cpu_limit: Option<String>,
    #[serde(default)]
    pub memory_limit: Option<String>,
    /// Pod annotations, admin only: `io.katacontainers.*` annotations change
    /// how the guest VM is built.
    #[serde(default)]
    pub annotations: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workload {
    pub name: String,
    pub namespace: String,
    pub phase: String,
    pub runtime_class: Option<String>,
    pub pool: Option<String>,
    pub node: Option<String>,
}

impl From<Pod> for Workload {
    fn from(p: Pod) -> Self {
        let spec = p.spec.as_ref();
        Workload {
            name: p.name_any(),
            namespace: p.namespace().unwrap_or_default(),
            phase: p
                .status
                .as_ref()
                .and_then(|s| s.phase.clone())
                .unwrap_or_else(|| "Unknown".into()),
            runtime_class: spec.and_then(|s| s.runtime_class_name.clone()),
            pool: p.labels().get(KATA_POOL_LABEL).cloned(),
            node: spec.and_then(|s| s.node_name.clone()),
        }
    }
}

fn containers(req: &WorkloadRequest) -> Vec<ContainerSpec> {
    match &req.containers {
        Some(c) => c.clone(),
        None => vec![ContainerSpec {
            name: "workload".into(),
            image: req.image.clone(),
            command: req.command.clone(),
            ..Default::default()
        }],
    }
}

pub fn build_pod(req: &WorkloadRequest, pool: &RuntimePool) -> Result<Pod> {
    let invalid = |m: String| Err(AppError::ValidationError(m));
    crate::routes::validate_k8s_name(&req.name, "Name")?;
    crate::routes::validate_k8s_name(&req.namespace, "Namespace")?;

    let specs = containers(req);
    if specs.is_empty() {
        return invalid("containers must not be empty".into());
    }
    let mut seen = std::collections::HashSet::new();
    for c in &specs {
        crate::routes::validate_k8s_name(&c.name, "Container name")?;
        if c.image.trim().is_empty() {
            return invalid(format!("container '{}' needs an image", c.name));
        }
        if !seen.insert(c.name.as_str()) {
            return invalid("container names must be unique".into());
        }
    }

    let gpus = req.gpu_count.unwrap_or(0);
    if gpus > 0 && !pool.gpu {
        return invalid(format!("pool '{}' does not allow GPUs", pool.name));
    }
    let mut limits = BTreeMap::new();
    if gpus > 0 {
        limits.insert("nvidia.com/gpu".to_string(), Quantity(gpus.to_string()));
    }
    for (key, value) in [("cpu", &req.cpu_limit), ("memory", &req.memory_limit)] {
        if let Some(v) = value.as_deref().filter(|v| !v.is_empty()) {
            limits.insert(key.to_string(), Quantity(v.to_string()));
        }
    }

    let containers = specs
        .into_iter()
        .enumerate()
        .map(|(i, c)| Container {
            name: c.name,
            image: Some(c.image),
            command: c.command.filter(|c| !c.is_empty()),
            env: c.env.map(|m| {
                m.into_iter()
                    .map(|(name, value)| EnvVar {
                        name,
                        value: Some(value),
                        ..Default::default()
                    })
                    .collect()
            }),
            ports: c.ports.map(|ps| {
                ps.into_iter()
                    .map(|p| ContainerPort {
                        container_port: i32::from(p.container_port),
                        name: p.name,
                        protocol: p.protocol,
                        ..Default::default()
                    })
                    .collect()
            }),
            resources: (i == 0 && !limits.is_empty()).then(|| ResourceRequirements {
                limits: Some(limits.clone()),
                ..Default::default()
            }),
            security_context: Some(SecurityContext {
                privileged: Some(false),
                allow_privilege_escalation: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        })
        .collect();

    let labels = BTreeMap::from([
        ("app".to_string(), req.name.clone()),
        (KATA_POD_LABEL.to_string(), "true".to_string()),
        (KATA_POOL_LABEL.to_string(), pool.name.clone()),
    ]);

    Ok(Pod {
        metadata: kube::api::ObjectMeta {
            name: Some(req.name.clone()),
            namespace: Some(req.namespace.clone()),
            labels: Some(labels),
            annotations: req.annotations.clone().filter(|a| !a.is_empty()),
            ..Default::default()
        },
        spec: Some(PodSpec {
            runtime_class_name: Some(pool.runtime_class.clone()),
            containers,
            restart_policy: Some("Never".into()),
            automount_service_account_token: Some(false),
            node_selector: (!pool.node_selector.is_empty()).then(|| pool.node_selector.clone()),
            ..Default::default()
        }),
        status: None,
    })
}

pub async fn create(client: Client, req: &WorkloadRequest) -> Result<Workload> {
    let pool = find_pool(&client, &req.runtime_pool_ref).await?;
    let pod = build_pod(req, &pool)?;
    let api: Api<Pod> = Api::namespaced(client, &req.namespace);
    Ok(api.create(&PostParams::default(), &pod).await?.into())
}

/// Pods created here, in the given namespaces (`None` = the whole cluster).
pub async fn list(client: Client, namespaces: Option<&[String]>) -> Result<Vec<Workload>> {
    let params = ListParams::default().labels(KATA_POD_LABEL);
    let apis: Vec<Api<Pod>> = match namespaces {
        None => vec![Api::all(client)],
        Some(ns) => ns
            .iter()
            .map(|n| Api::namespaced(client.clone(), n))
            .collect(),
    };
    let mut out = Vec::new();
    for api in apis {
        out.extend(
            api.list(&params)
                .await?
                .items
                .into_iter()
                .map(Workload::from),
        );
    }
    Ok(out)
}

pub async fn delete(client: Client, namespace: &str, name: &str) -> Result<()> {
    crate::routes::validate_k8s_name(namespace, "Namespace")?;
    crate::routes::validate_k8s_name(name, "Name")?;
    let api: Api<Pod> = Api::namespaced(client, namespace);
    if !api.get(name).await?.labels().contains_key(KATA_POD_LABEL) {
        return Err(AppError::Forbidden(format!(
            "pod '{name}' was not created by Ragnarok"
        )));
    }
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kata::pools::builtin_pools;

    fn pool(name: &str) -> RuntimePool {
        builtin_pools()
            .into_iter()
            .find(|p| p.name == name)
            .unwrap()
    }

    fn request() -> WorkloadRequest {
        WorkloadRequest {
            name: "demo".into(),
            namespace: "default".into(),
            runtime_pool_ref: "kata".into(),
            image: "busybox:1.37".into(),
            ..Default::default()
        }
    }

    #[test]
    fn pod_uses_the_pool_runtime_class() {
        let pod = build_pod(&request(), &pool("kata-snp")).unwrap();
        let spec = pod.spec.unwrap();
        assert_eq!(spec.runtime_class_name.as_deref(), Some("kata-qemu-snp"));
        assert_eq!(spec.automount_service_account_token, Some(false));
        assert!(pod.metadata.labels.unwrap().contains_key(KATA_POD_LABEL));
        assert!(pod.metadata.annotations.is_none());
    }

    #[test]
    fn gpu_needs_a_gpu_pool_and_is_requested_once() {
        let mut req = request();
        req.gpu_count = Some(1);
        assert!(build_pod(&req, &pool("kata")).is_err());

        req.containers = Some(vec![
            ContainerSpec {
                name: "a".into(),
                image: "x".into(),
                ..Default::default()
            },
            ContainerSpec {
                name: "b".into(),
                image: "y".into(),
                ..Default::default()
            },
        ]);
        let spec = build_pod(&req, &pool("kata-gpu-snp"))
            .unwrap()
            .spec
            .unwrap();
        assert!(spec.containers[0].resources.is_some());
        assert!(spec.containers[1].resources.is_none());
    }

    #[test]
    fn rejects_missing_image_and_duplicate_names() {
        let mut req = request();
        req.image = String::new();
        assert!(build_pod(&req, &pool("kata")).is_err());
        let c = ContainerSpec {
            name: "a".into(),
            image: "x".into(),
            ..Default::default()
        };
        req.containers = Some(vec![c.clone(), c]);
        assert!(build_pod(&req, &pool("kata")).is_err());
    }
}
