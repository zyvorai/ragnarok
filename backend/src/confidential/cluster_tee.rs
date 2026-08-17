// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Cluster-wide TEE capability inventory from Kubernetes node labels.

use crate::confidential::tee::ClusterTeeStatus;
use k8s_openapi::api::core::v1::Node;
use kube::{Api, Client};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct InventoryCache {
    fetched_at: Instant,
    by_cluster: HashMap<String, Vec<ClusterTeeStatus>>,
}

static INVENTORY_CACHE: Mutex<Option<InventoryCache>> = Mutex::new(None);

fn inventory_cache_ttl() -> Duration {
    let secs = std::env::var("RAGNAROK_TEE_INVENTORY_CACHE_TTL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(15);
    Duration::from_secs(secs.max(1))
}

pub async fn inventory_cluster(
    client: Client,
    cluster_name: &str,
) -> anyhow::Result<Vec<ClusterTeeStatus>> {
    if let Ok(guard) = INVENTORY_CACHE.lock() {
        if let Some(ref cache) = *guard {
            if cache.fetched_at.elapsed() < inventory_cache_ttl() {
                if let Some(rows) = cache.by_cluster.get(cluster_name) {
                    return Ok(rows.clone());
                }
            }
        }
    }

    let rows = inventory_cluster_uncached(client, cluster_name).await?;
    if let Ok(mut guard) = INVENTORY_CACHE.lock() {
        let entry = guard.get_or_insert_with(|| InventoryCache {
            fetched_at: Instant::now(),
            by_cluster: HashMap::new(),
        });
        entry.fetched_at = Instant::now();
        entry
            .by_cluster
            .insert(cluster_name.to_string(), rows.clone());
    }
    Ok(rows)
}

pub const LABEL_SNP: &str = "node.kubernetes.io/sev-snp";
pub const LABEL_SEV: &str = "feature.node.kubernetes.io/sev";
pub const LABEL_TDX: &str = "feature.node.kubernetes.io/tdx";

async fn inventory_cluster_uncached(
    client: Client,
    cluster_name: &str,
) -> anyhow::Result<Vec<ClusterTeeStatus>> {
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
