// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Kata confidential GPU workload pod builder (K1 single-container, K2 multi-container).

use k8s_openapi::api::core::v1::{
    Container, ContainerPort, EnvVar, Pod, PodSpec, ResourceRequirements, SecurityContext,
};
use k8s_openapi::apimachinery::pkg::api::resource::Quantity;
use kube::api::{Api, DeleteParams, PostParams};
use kube::Client;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::runtime_pool::{apply_runtime_labels, find_pool, list_runtime_pools, RuntimePoolSpec};
use super::security_profile::resolve_profile;

const CRIO_CONTAINER_TYPE_KEY: &str = "io.kubernetes.cri-o.ContainerType";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KataContainerPort {
    pub container_port: u32,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KataContainerSpec {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub env: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub ports: Option<Vec<KataContainerPort>>,
    #[serde(default)]
    pub command: Option<Vec<String>>,
}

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
    pub annotations: Option<BTreeMap<String, String>>,
    /// K2: additional containers in the same Kata VM (sidecars).
    #[serde(default)]
    pub containers: Option<Vec<KataContainerSpec>>,
    /// CRI-O/Kata sandbox vs container annotation presets merged into pod annotations.
    #[serde(default)]
    pub sandbox_annotations: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KataWorkloadResponse {
    pub name: String,
    pub namespace: String,
    pub runtime_class: String,
    pub pool: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_count: Option<usize>,
}

pub async fn create_kata_workload(
    client: Client,
    req: KataWorkloadRequest,
) -> Result<KataWorkloadResponse, anyhow::Error> {
    let pools = list_runtime_pools(Some(client.clone())).await;
    let pool = find_pool(&pools, &req.runtime_pool_ref)
        .ok_or_else(|| anyhow::anyhow!("Unknown runtime pool '{}'", req.runtime_pool_ref))?;

    super::sovereign::enforce_pool_region(pool).map_err(|e| anyhow::anyhow!(e))?;

    if !pool.workload_kind.contains("kata") && pool.workload_kind != "both" {
        anyhow::bail!("pool '{}' does not allow kata workloads", pool.name);
    }

    validate_pool_compatibility(&req, pool)?;

    let profile = req
        .security_profile
        .as_deref()
        .or_else(|| pool.security_profiles.first().map(|s| s.as_str()))
        .unwrap_or("standard-confidential");

    let container_count = resolved_containers(&req).len();
    let pod = build_pod(&req, pool, profile)?;
    let api: Api<Pod> = Api::namespaced(client, &req.namespace);
    api.create(&PostParams::default(), &pod).await?;

    Ok(KataWorkloadResponse {
        name: req.name,
        namespace: req.namespace,
        runtime_class: pool.runtime_class.clone(),
        pool: pool.name.clone(),
        container_count: if container_count > 1 {
            Some(container_count)
        } else {
            None
        },
    })
}

fn validate_pool_compatibility(
    req: &KataWorkloadRequest,
    pool: &RuntimePoolSpec,
) -> Result<(), anyhow::Error> {
    let gpu_requested = req.gpu_count.unwrap_or(0) > 0;
    if gpu_requested && !pool.gpu {
        anyhow::bail!(
            "pool '{}' is not GPU-enabled; set gpuCount to 0 or choose a GPU pool",
            pool.name
        );
    }

    let runtime_class = pool.runtime_class.to_lowercase();
    for spec in resolved_containers(req) {
        let img = spec.image.to_lowercase();
        if img.contains("cuda") || img.contains("nvidia") {
            if !pool.gpu {
                anyhow::bail!(
                    "container '{}' image looks GPU-specific but pool '{}' has gpu=false",
                    spec.name,
                    pool.name
                );
            }
            if !runtime_class.contains("gpu") && !runtime_class.contains("nvidia") {
                anyhow::bail!(
                    "pool '{}' runtimeClass '{}' is incompatible with GPU container images",
                    pool.name,
                    pool.runtime_class
                );
            }
        }
    }

    if let Some(extra) = &req.containers {
        if extra.is_empty() {
            anyhow::bail!("containers must be non-empty when provided");
        }
        let names: Vec<_> = extra.iter().map(|c| c.name.as_str()).collect();
        if names.iter().any(|n| n.is_empty()) {
            anyhow::bail!("each container requires a name");
        }
        let unique: std::collections::HashSet<_> = names.iter().copied().collect();
        if unique.len() != names.len() {
            anyhow::bail!("container names must be unique");
        }
    }

    Ok(())
}

fn resolved_containers(req: &KataWorkloadRequest) -> Vec<KataContainerSpec> {
    if let Some(extra) = &req.containers {
        if !extra.is_empty() {
            return extra.clone();
        }
    }
    vec![KataContainerSpec {
        name: "workload".into(),
        image: req.image.clone(),
        env: None,
        ports: None,
        command: req.command.clone(),
    }]
}

fn merge_annotations(req: &KataWorkloadRequest) -> BTreeMap<String, String> {
    let mut merged = req.annotations.clone().unwrap_or_default();
    if let Some(sandbox) = &req.sandbox_annotations {
        merged.extend(sandbox.clone());
    }
    if !merged.contains_key(CRIO_CONTAINER_TYPE_KEY) {
        merged.insert(CRIO_CONTAINER_TYPE_KEY.into(), "sandbox".into());
    }
    merged
}

fn build_container(spec: &KataContainerSpec, shared_limits: &BTreeMap<String, Quantity>) -> Container {
    let ports = spec.ports.as_ref().map(|ps| {
        ps.iter()
            .map(|p| ContainerPort {
                container_port: p.container_port as i32,
                name: p.name.clone(),
                protocol: p.protocol.clone(),
                ..Default::default()
            })
            .collect()
    });

    let env = spec.env.as_ref().map(|m| {
        m.iter()
            .map(|(k, v)| EnvVar {
                name: k.clone(),
                value: Some(v.clone()),
                ..Default::default()
            })
            .collect()
    });

    Container {
        name: spec.name.clone(),
        image: Some(spec.image.clone()),
        command: spec.command.clone(),
        ports,
        env,
        resources: Some(ResourceRequirements {
            limits: if shared_limits.is_empty() {
                None
            } else {
                Some(shared_limits.clone())
            },
            ..Default::default()
        }),
        security_context: Some(SecurityContext {
            privileged: Some(false),
            ..Default::default()
        }),
        ..Default::default()
    }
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

    let specs = resolved_containers(req);
    let containers: Vec<Container> = specs
        .iter()
        .map(|s| build_container(s, &limits))
        .collect();

    let _resolved = resolve_profile(profile, pool);
    let runtime_class = pool.runtime_class.clone();
    let annotations = merge_annotations(req);

    Ok(Pod {
        metadata: kube::api::ObjectMeta {
            name: Some(req.name.clone()),
            namespace: Some(req.namespace.clone()),
            labels: Some(k8s_labels),
            annotations: if annotations.is_empty() {
                None
            } else {
                Some(annotations)
            },
            ..Default::default()
        },
        spec: Some(PodSpec {
            runtime_class_name: Some(runtime_class.clone()),
            containers,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu_pool() -> RuntimePoolSpec {
        RuntimePoolSpec {
            name: "pool-ai-gpu-snp".into(),
            display_name: "AI GPU SNP".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-qemu-nvidia-gpu-snp".into(),
            workload_kind: "kata".into(),
            region: None,
            tenant_refs: vec![],
            gpu: true,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec!["standard-confidential".into()],
            node_selector: BTreeMap::new(),
        }
    }

    fn snp_pool() -> RuntimePoolSpec {
        RuntimePoolSpec {
            name: "pool-standard-confidential-snp".into(),
            display_name: "Standard SNP".into(),
            tee: "sev-snp".into(),
            runtime_class: "kata-clh-snp".into(),
            workload_kind: "both".into(),
            region: None,
            tenant_refs: vec![],
            gpu: false,
            firmware_policy: "measured-boot".into(),
            security_profiles: vec!["standard-confidential".into()],
            node_selector: BTreeMap::new(),
        }
    }

    #[test]
    fn build_pod_single_container() {
        let req = KataWorkloadRequest {
            name: "test-pod".into(),
            namespace: "ragnarok-vms".into(),
            image: "busybox:1.36".into(),
            runtime_pool_ref: "pool-standard-confidential-snp".into(),
            security_profile: None,
            command: Some(vec!["sleep".into(), "3600".into()]),
            gpu_count: None,
            cpu_limit: None,
            memory_limit: None,
            annotations: None,
            containers: None,
            sandbox_annotations: None,
        };
        let pod = build_pod(&req, &snp_pool(), "standard-confidential").unwrap();
        assert_eq!(pod.spec.as_ref().unwrap().containers.len(), 1);
        assert_eq!(
            pod.spec.as_ref().unwrap().runtime_class_name.as_deref(),
            Some("kata-clh-snp")
        );
    }

    #[test]
    fn build_pod_multi_container_sidecar() {
        let req = KataWorkloadRequest {
            name: "multi".into(),
            namespace: "ragnarok-vms".into(),
            image: "busybox:1.36".into(),
            runtime_pool_ref: "pool-ai-gpu-snp".into(),
            security_profile: None,
            command: None,
            gpu_count: Some(1),
            cpu_limit: None,
            memory_limit: None,
            annotations: None,
            containers: Some(vec![
                KataContainerSpec {
                    name: "app".into(),
                    image: "nvidia/cuda:12.0-base".into(),
                    env: None,
                    ports: Some(vec![KataContainerPort {
                        container_port: 8080,
                        name: Some("http".into()),
                        protocol: None,
                    }]),
                    command: Some(vec!["sleep".into(), "3600".into()]),
                },
                KataContainerSpec {
                    name: "log-agent".into(),
                    image: "fluent/fluent-bit:2.2".into(),
                    env: Some(BTreeMap::from([("LOG_LEVEL".into(), "info".into())])),
                    ports: None,
                    command: None,
                },
            ]),
            sandbox_annotations: None,
        };
        let pod = build_pod(&req, &gpu_pool(), "standard-confidential").unwrap();
        let spec = pod.spec.as_ref().unwrap();
        assert_eq!(spec.containers.len(), 2);
        assert_eq!(spec.containers[0].name, "app");
        assert_eq!(spec.containers[1].name, "log-agent");
        let ann = pod.metadata.annotations.as_ref().unwrap();
        assert!(ann.contains_key("io.kubernetes.cri-o.ContainerType"));
    }

    #[test]
    fn reject_gpu_on_non_gpu_pool() {
        let req = KataWorkloadRequest {
            name: "bad".into(),
            namespace: "default".into(),
            image: "busybox".into(),
            runtime_pool_ref: "pool-standard-confidential-snp".into(),
            security_profile: None,
            command: None,
            gpu_count: Some(1),
            cpu_limit: None,
            memory_limit: None,
            annotations: None,
            containers: None,
            sandbox_annotations: None,
        };
        assert!(validate_pool_compatibility(&req, &snp_pool()).is_err());
    }
}
