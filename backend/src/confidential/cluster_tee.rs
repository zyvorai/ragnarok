// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Cluster-wide TEE capability inventory from Kubernetes node labels.

use crate::confidential::tee::ClusterTeeStatus;
use k8s_openapi::api::core::v1::Node;
use kube::{Api, Client};

pub const LABEL_SNP: &str = "node.kubernetes.io/sev-snp";
pub const LABEL_SEV: &str = "feature.node.kubernetes.io/sev";
pub const LABEL_TDX: &str = "feature.node.kubernetes.io/tdx";

pub async fn inventory_cluster(client: Client, cluster_name: &str) -> anyhow::Result<Vec<ClusterTeeStatus>> {
    let nodes: Api<Node> = Api::all(client);
    let list = nodes.list(&kube::api::ListParams::default()).await?;

    let mut nodes_with_snp = 0u32;
    let mut nodes_with_tdx = 0u32;
    let mut label_samples = Vec::new();

    for node in &list.items {
        let labels = node.metadata.labels.as_ref();
        let snp = node_has_label_true(labels, LABEL_SNP)
            || node_has_label_true(labels, "kubevirt.io/sev-snp");
        let tdx = node_has_label_true(labels, LABEL_TDX);
        let sev = node_has_label_true(labels, LABEL_SEV);

        if snp {
            nodes_with_snp += 1;
            if label_samples.len() < 5 {
                label_samples.push(format!("{}: sev-snp", node_name(node)));
            }
        }
        if tdx {
            nodes_with_tdx += 1;
            if label_samples.len() < 8 {
                label_samples.push(format!("{}: tdx", node_name(node)));
            }
        }
        if sev && !snp && label_samples.len() < 10 {
            label_samples.push(format!("{}: sev", node_name(node)));
        }
    }

    Ok(vec![ClusterTeeStatus {
        cluster: cluster_name.to_string(),
        nodes_with_snp,
        nodes_with_tdx,
        total_nodes: list.items.len() as u32,
        labels: label_samples,
    }])
}

pub fn node_has_label_true(
    labels: Option<&std::collections::BTreeMap<String, String>>,
    key: &str,
) -> bool {
    labels
        .and_then(|l| l.get(key))
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
}

fn node_name(node: &Node) -> String {
    node.metadata
        .name
        .clone()
        .unwrap_or_else(|| "unknown".into())
}
