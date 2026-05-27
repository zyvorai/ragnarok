// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Per-node TEE / firmware inventory from Kubernetes node labels.

use k8s_openapi::api::core::v1::Node;
use kube::api::{Api, ListParams};
use kube::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareNodeEntry {
    pub node: String,
    pub sev_snp: bool,
    pub tdx: bool,
    pub gpu: bool,
    pub firmware_version: Option<String>,
    pub microcode_version: Option<String>,
    pub measured_boot_hint: Option<String>,
    pub kubevirt_tee: Option<String>,
    pub labels: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareInventory {
    pub nodes: Vec<FirmwareNodeEntry>,
    pub total_nodes: u32,
    pub snp_nodes: u32,
    pub tdx_nodes: u32,
}

pub async fn collect_firmware_inventory(client: Client) -> Result<FirmwareInventory, kube::Error> {
    let api: Api<Node> = Api::all(client);
    let list = api.list(&ListParams::default()).await?;
    let mut nodes = Vec::new();
    let mut snp = 0u32;
    let mut tdx = 0u32;

    for node in list.items {
        let name = node.metadata.name.clone().unwrap_or_default();
        let labels = node
            .metadata
            .labels
            .clone()
            .unwrap_or_default()
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>();

        let sev_snp = labels
            .get("node.kubernetes.io/sev-snp")
            .map(|v| v == "true")
            .unwrap_or(false);
        let node_tdx = labels
            .get("intel.feature.node.kubernetes.io/tdx")
            .or_else(|| labels.get("feature.node.kubernetes.io/tdx"))
            .map(|v| v == "true")
            .unwrap_or(false);
        let gpu = labels.contains_key("nvidia.com/gpu.present")
            || labels.get("nvidia.com/gpu").map(|v| v != "0").unwrap_or(false);

        if sev_snp {
            snp += 1;
        }
        if node_tdx {
            tdx += 1;
        }

        let firmware_version = labels
            .get("ragnarok.zyvor.dev/firmware-version")
            .or_else(|| labels.get("node.kubernetes.io/bios-version"))
            .cloned();
        let microcode_version = labels
            .get("ragnarok.zyvor.dev/microcode-version")
            .cloned();
        let measured_boot_hint = labels
            .get("ragnarok.zyvor.dev/measured-boot")
            .cloned();
        let kubevirt_tee = labels
            .get("kubevirt.io/tee")
            .or_else(|| labels.get("ragnarok.zyvor.dev/tee"))
            .cloned();

        nodes.push(FirmwareNodeEntry {
            node: name,
            sev_snp,
            tdx: node_tdx,
            gpu,
            firmware_version,
            microcode_version,
            measured_boot_hint,
            kubevirt_tee,
            labels,
        });
    }

    let total = nodes.len() as u32;
    Ok(FirmwareInventory {
        nodes,
        total_nodes: total,
        snp_nodes: snp,
        tdx_nodes: tdx,
    })
}
