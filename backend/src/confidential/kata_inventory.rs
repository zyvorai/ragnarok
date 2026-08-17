// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Live Kata inventory — RuntimeClasses and Kata-labeled pods in cluster.

use k8s_openapi::api::core::v1::Pod;
use k8s_openapi::api::node::v1::RuntimeClass;
use kube::api::{Api, ListParams};
use kube::Client;
use serde::{Deserialize, Serialize};

use super::fabric_probes::RuntimeClassProbe;

pub const KATA_POD_LABEL: &str = "ragnarok.zyvor.dev/kata-workload";
pub const KATA_POOL_LABEL: &str = "ragnarok.zyvor.dev/runtime-pool";

/// All Kata-related RuntimeClass names from official CoCo + Zyvor charts.
pub const KNOWN_KATA_RUNTIME_CLASSES: &[&str] = &[
    "kata-qemu",
    "kata-qemu-snp",
    "kata-qemu-tdx",
    "kata-qemu-sev",
    "kata-qemu-nvidia-gpu-snp",
    "kata-qemu-nvidia-gpu-tdx",
    "kata-clh-snp",
    "kata-clh-tdx",
    "kata-clh-gpu-snp",
    "kata-clh",
    "kata-fc",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataInventory {
    pub runtime_classes: Vec<RuntimeClassProbe>,
    pub runtime_classes_ready: u32,
    pub kata_pods: Vec<KataPodRow>,
    pub coco_namespace_exists: bool,
    pub nested_virt_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataPodRow {
    pub name: String,
    pub namespace: String,
    pub phase: String,
    pub runtime_class: Option<String>,
    pub pool: Option<String>,
    pub node: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataPreflight {
    pub can_run_kata: bool,
    pub kvm_available: bool,
    pub coco_installed: bool,
    pub runtime_classes_ready: u32,
    pub notes: Vec<String>,
}

pub async fn inventory(client: Option<&Client>) -> KataInventory {
    let Some(c) = client else {
        return KataInventory {
            runtime_classes: probe_names(None),
            runtime_classes_ready: 0,
            kata_pods: vec![],
            coco_namespace_exists: false,
            nested_virt_hint: "No cluster client".into(),
        };
    };

    let runtime_classes = list_kata_runtime_classes(c).await;
    let ready = runtime_classes.iter().filter(|r| r.present).count() as u32;
    let kata_pods = list_kata_pods(c).await;
    let coco = super::fabric_probes::probe_cluster(Some(c)).await;

    KataInventory {
        runtime_classes_ready: ready,
        runtime_classes,
        kata_pods,
        coco_namespace_exists: coco.coco.namespace_exists,
        nested_virt_hint: nested_virt_note(),
    }
}

pub async fn preflight(client: Option<&Client>) -> KataPreflight {
    let inv = inventory(client).await;
    let kvm = std::path::Path::new("/dev/kvm").exists()
        || std::env::var("RAGNAROK_KATA_SIMULATE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

    let mut notes = Vec::new();
    if !kvm {
        notes.push(
            "Host /dev/kvm not visible to API pod — Kata requires nested virt or bare metal".into(),
        );
    }
    if !inv.coco_namespace_exists {
        notes.push("Install CoCo: ./scripts/install-confidential-kata.sh".into());
    }
    if inv.runtime_classes_ready == 0 {
        notes.push("No Kata RuntimeClasses found — apply charts/zyvor-confidential-kata".into());
    }
    notes.push(inv.nested_virt_hint.clone());

    let can_run = kvm && inv.runtime_classes_ready > 0;

    KataPreflight {
        can_run_kata: can_run,
        kvm_available: kvm,
        coco_installed: inv.coco_namespace_exists,
        runtime_classes_ready: inv.runtime_classes_ready,
        notes,
    }
}

async fn list_kata_runtime_classes(client: &Client) -> Vec<RuntimeClassProbe> {
    let api: Api<RuntimeClass> = Api::all(client.clone());
    let listed = api.list(&ListParams::default()).await.ok();
    let present: std::collections::HashMap<String, String> = listed
        .map(|list| {
            list.items
                .into_iter()
                .filter_map(|rc| {
                    let name = rc.metadata.name?;
                    let handler = rc.handler.clone();
                    Some((name, handler))
                })
                .collect()
        })
        .unwrap_or_default();

    KNOWN_KATA_RUNTIME_CLASSES
        .iter()
        .map(|name| {
            let handler = present.get(*name).cloned();
            RuntimeClassProbe {
                name: (*name).into(),
                present: handler.is_some(),
                handler,
            }
        })
        .collect()
}

fn probe_names(_client: Option<&Client>) -> Vec<RuntimeClassProbe> {
    KNOWN_KATA_RUNTIME_CLASSES
        .iter()
        .map(|name| RuntimeClassProbe {
            name: (*name).into(),
            present: false,
            handler: None,
        })
        .collect()
}

async fn list_kata_pods(client: &Client) -> Vec<KataPodRow> {
    let api: Api<Pod> = Api::all(client.clone());
    let Ok(list) = api
        .list(&ListParams::default().labels(KATA_POD_LABEL))
        .await
    else {
        return vec![];
    };

    list.items
        .into_iter()
        .filter_map(|p| {
            let name = p.metadata.name?;
            let namespace = p.metadata.namespace?;
            let phase = p
                .status
                .as_ref()?
                .phase
                .clone()
                .unwrap_or_else(|| "Unknown".into());
            let runtime_class = p.spec.as_ref()?.runtime_class_name.clone();
            let pool = p
                .metadata
                .labels
                .as_ref()
                .and_then(|l| l.get(KATA_POOL_LABEL).cloned());
            let node = p.spec.as_ref()?.node_name.clone();
            Some(KataPodRow {
                name,
                namespace,
                phase,
                runtime_class,
                pool,
                node,
            })
        })
        .collect()
}

fn nested_virt_note() -> String {
    "Kata requires nested virtualization or bare metal (see kata-containers.github.io install guides)".into()
}
