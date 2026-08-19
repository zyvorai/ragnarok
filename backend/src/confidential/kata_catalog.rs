// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Kata Containers feature catalog derived from official docs.
//! https://kata-containers.github.io/kata-containers/

use serde::{Deserialize, Serialize};

const CRIO_CONTAINER_TYPE_KEY: &str = "io.kubernetes.cri-o.ContainerType";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataCatalog {
    pub version: String,
    pub docs_url: String,
    pub shim: KataShimInfo,
    pub hypervisors: Vec<KataHypervisor>,
    pub storage: Vec<KataFeature>,
    pub networking: Vec<KataFeature>,
    pub confidential: Vec<KataConfidentialRuntime>,
    pub kubernetes: KataKubernetesInfo,
    pub utilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataShimInfo {
    pub architecture: String,
    pub protocol: String,
    pub oci_compatible: bool,
    pub cri_compatible: bool,
    pub multi_container_per_vm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataHypervisor {
    pub id: String,
    pub name: String,
    pub language: String,
    pub architectures: Vec<String>,
    pub cri_compatibility: String,
    pub virtio_fs: bool,
    pub vfio: bool,
    pub hotplug: bool,
    pub recommended_for: Vec<String>,
    pub ragnarok_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataFeature {
    pub id: String,
    pub name: String,
    pub description: String,
    pub ragnarok_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataConfidentialRuntime {
    pub runtime_class: String,
    pub tee: String,
    pub gpu: bool,
    pub handler: String,
    pub ragnarok_pool: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataKubernetesInfo {
    pub runtime_class: bool,
    pub sandbox_annotation: String,
    pub container_annotation: String,
    pub pod_annotations_prefix: String,
}

pub fn build_catalog() -> KataCatalog {
    KataCatalog {
        version: "3.x (CoCo bundle)".into(),
        docs_url: "https://kata-containers.github.io/kata-containers/".into(),
        shim: KataShimInfo {
            architecture: "shimv2 — single containerd-shim-kata-v2 per pod".into(),
            protocol: "gRPC over socket (OCI lifecycle verbs)".into(),
            oci_compatible: true,
            cri_compatible: true,
            multi_container_per_vm: true,
        },
        hypervisors: vec![
            hypervisor(
                "dragonball",
                "Dragonball (built-in VMM)",
                "Rust",
                &["x86_64", "aarch64"],
                "Full",
                true,
                true,
                true,
                &["default", "high density", "fast startup"],
                "partial",
            ),
            hypervisor(
                "qemu",
                "QEMU/KVM",
                "C",
                &["x86_64", "aarch64", "ppc64le", "s390x", "riscv64"],
                "Full",
                true,
                true,
                true,
                &["production", "VFIO", "multi-arch", "SEV/SNP/TDX via CoCo"],
                "shipped",
            ),
            hypervisor(
                "cloud-hypervisor",
                "Cloud Hypervisor",
                "Rust",
                &["x86_64", "aarch64"],
                "Full",
                true,
                true,
                true,
                &["cloud-native", "seccomp isolation", "resize"],
                "shipped",
            ),
            hypervisor(
                "firecracker",
                "Firecracker",
                "Rust",
                &["x86_64", "aarch64"],
                "Partial",
                false,
                false,
                false,
                &["serverless", "minimal attack surface"],
                "partial",
            ),
        ],
        storage: vec![
            feature(
                "virtio-fs",
                "virtio-fs overlay",
                "Default shared rootfs via virtiofsd per VM",
                "shipped",
            ),
            feature(
                "virtio-scsi",
                "virtio-scsi block",
                "Block graph driver sharing",
                "shipped",
            ),
            feature(
                "devicemapper",
                "devicemapper direct block",
                "Hot-plug block devices; best I/O vs virtio-fs",
                "partial",
            ),
        ],
        networking: vec![
            feature(
                "tc-filter",
                "TC-filter veth↔tap",
                "Default CNI compatibility via traffic control redirect",
                "shipped",
            ),
            feature(
                "macvtap",
                "MACVTAP",
                "Legacy direct eth0 attachment",
                "partial",
            ),
            feature(
                "cni-cnm",
                "CNI + CNM",
                "Standard Kubernetes networking plugins",
                "shipped",
            ),
            feature(
                "net-hotplug",
                "Network hotplug",
                "Add/list/remove guest NICs and routes",
                "partial",
            ),
        ],
        confidential: vec![
            confidential_rc(
                "kata-qemu-snp",
                "sev-snp",
                false,
                "kata-qemu-snp",
                Some("pool-standard-confidential-snp"),
            ),
            confidential_rc("kata-qemu-tdx", "tdx", false, "kata-qemu-tdx", None),
            confidential_rc("kata-qemu-sev", "sev", false, "kata-qemu-sev", None),
            confidential_rc(
                "kata-qemu-nvidia-gpu-snp",
                "sev-snp",
                true,
                "kata-qemu-nvidia-gpu-snp",
                Some("pool-ai-gpu-snp"),
            ),
            confidential_rc(
                "kata-clh-snp",
                "sev-snp",
                false,
                "kata-qemu-snp",
                Some("pool-standard-confidential-snp"),
            ),
            confidential_rc("kata-clh-tdx", "tdx", false, "kata-qemu-tdx", None),
            confidential_rc(
                "kata-clh-gpu-snp",
                "sev-snp",
                true,
                "kata-qemu-nvidia-gpu-snp",
                Some("pool-ai-gpu-snp"),
            ),
        ],
        kubernetes: KataKubernetesInfo {
            runtime_class: true,
            sandbox_annotation: "io.kubernetes.cri-o.ContainerType=sandbox".into(),
            container_annotation: "io.kubernetes.cri-o.ContainerType=container".into(),
            pod_annotations_prefix: "io.katacontainers.".into(),
        },
        utilities: vec![
            "kata-runtime exec — enter VM root environment".into(),
            "kata-runtime policy set — agent API policy (Rego/genpolicy)".into(),
            "kata-manager -L / -S — switch hypervisor".into(),
            "kata-collect-data.sh — diagnostics".into(),
        ],
    }
}

// Private catalog-data builder with one positional arg per KataHypervisor field; only 5
// call sites, all in this file. A builder/struct-arg refactor isn't worth it for that.
#[allow(clippy::too_many_arguments)]
fn hypervisor(
    id: &str,
    name: &str,
    language: &str,
    arch: &[&str],
    cri: &str,
    virtio_fs: bool,
    vfio: bool,
    hotplug: bool,
    recommended: &[&str],
    status: &str,
) -> KataHypervisor {
    KataHypervisor {
        id: id.into(),
        name: name.into(),
        language: language.into(),
        architectures: arch.iter().map(|s| (*s).into()).collect(),
        cri_compatibility: cri.into(),
        virtio_fs,
        vfio,
        hotplug,
        recommended_for: recommended.iter().map(|s| (*s).into()).collect(),
        ragnarok_status: status.into(),
    }
}

fn feature(id: &str, name: &str, description: &str, status: &str) -> KataFeature {
    KataFeature {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        ragnarok_status: status.into(),
    }
}

fn confidential_rc(
    runtime_class: &str,
    tee: &str,
    gpu: bool,
    handler: &str,
    pool: Option<&str>,
) -> KataConfidentialRuntime {
    KataConfidentialRuntime {
        runtime_class: runtime_class.into(),
        tee: tee.into(),
        gpu,
        handler: handler.into(),
        ragnarok_pool: pool.map(str::to_string),
    }
}

/// K3 — workload templates derived from the confidential runtime catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataWorkloadTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tee: String,
    pub runtime_pool_ref: String,
    pub runtime_class: String,
    pub gpu_count: u32,
    pub image: String,
    #[serde(default)]
    pub containers: Vec<KataTemplateContainer>,
    #[serde(default)]
    pub annotations: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub command: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataTemplateContainer {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub command: Vec<String>,
}

pub fn build_templates() -> Vec<KataWorkloadTemplate> {
    let catalog = build_catalog();
    let mut out = Vec::new();

    for rc in &catalog.confidential {
        let pool = rc
            .ragnarok_pool
            .clone()
            .unwrap_or_else(|| format!("pool-{}-{}", rc.tee, if rc.gpu { "gpu" } else { "std" }));

        let (id, name, image, gpu_count, containers) = if rc.gpu {
            (
                format!("{}-gpu", rc.tee),
                format!("{} GPU confidential workload", rc.tee.to_uppercase()),
                "nvidia/cuda:12.0-base-ubuntu22.04".into(),
                1u32,
                vec![
                    KataTemplateContainer {
                        name: "gpu-workload".into(),
                        image: "nvidia/cuda:12.0-base-ubuntu22.04".into(),
                        command: vec!["sleep".into(), "3600".into()],
                    },
                    KataTemplateContainer {
                        name: "metrics".into(),
                        image: "prom/node-exporter:v1.7.0".into(),
                        command: vec![],
                    },
                ],
            )
        } else {
            (
                rc.tee.clone(),
                format!("{} confidential sandbox", rc.tee.to_uppercase()),
                "busybox:1.36".into(),
                0u32,
                vec![],
            )
        };

        let mut annotations = std::collections::BTreeMap::new();
        annotations.insert(CRIO_CONTAINER_TYPE_KEY.into(), "sandbox".into());
        annotations.insert(
            "io.katacontainers.config.hypervisor.default_vcpus".into(),
            if rc.gpu { "4".into() } else { "2".into() },
        );
        annotations.insert(
            "io.katacontainers.config.hypervisor.default_memory".into(),
            if rc.gpu { "8192".into() } else { "2048".into() },
        );

        out.push(KataWorkloadTemplate {
            id,
            name,
            description: format!(
                "Kata {} template via runtime class {}",
                rc.tee, rc.runtime_class
            ),
            tee: rc.tee.clone(),
            runtime_pool_ref: pool,
            runtime_class: rc.runtime_class.clone(),
            gpu_count,
            image,
            containers,
            annotations,
            command: vec!["sleep".into(), "3600".into()],
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_all_four_hypervisors() {
        let catalog = build_catalog();
        let ids: Vec<&str> = catalog.hypervisors.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(catalog.hypervisors.len(), 4);
        for expected in ["dragonball", "qemu", "cloud-hypervisor", "firecracker"] {
            assert!(ids.contains(&expected), "missing hypervisor {expected}");
        }
    }

    #[test]
    fn gpu_confidential_runtimes_map_to_ai_gpu_pool() {
        let catalog = build_catalog();
        let gpu_runtimes: Vec<_> = catalog.confidential.iter().filter(|rc| rc.gpu).collect();
        assert!(!gpu_runtimes.is_empty());
        for rc in gpu_runtimes {
            assert_eq!(rc.ragnarok_pool.as_deref(), Some("pool-ai-gpu-snp"));
        }
    }

    #[test]
    fn build_templates_covers_every_confidential_runtime() {
        let catalog = build_catalog();
        let templates = build_templates();
        assert_eq!(templates.len(), catalog.confidential.len());
        assert!(templates.iter().any(|t| t.gpu_count > 0));
        assert!(templates.iter().any(|t| t.gpu_count == 0));
    }

    #[test]
    fn gpu_templates_request_more_resources_than_non_gpu() {
        let templates = build_templates();
        let gpu = templates.iter().find(|t| t.gpu_count > 0).unwrap();
        let non_gpu = templates.iter().find(|t| t.gpu_count == 0).unwrap();
        let vcpus = |t: &KataWorkloadTemplate| {
            t.annotations
                .get("io.katacontainers.config.hypervisor.default_vcpus")
                .unwrap()
                .clone()
        };
        assert_ne!(vcpus(gpu), vcpus(non_gpu));
        assert!(!gpu.containers.is_empty());
    }
}
