// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Which nodes can run Ephemera VMs — a plain node label, not a pool CRD.
//!
//! `DisposableVm.spec.node` is a mandatory exact node name (matched by the
//! per-node operator with in-process string equality, not a label selector
//! the scheduler resolves) — so there's no "pick a pool, let something else
//! place it across candidate nodes" concept to serve here, unlike Kata's
//! `RuntimePool`. Callers just need "which nodes are ephemera-capable" to
//! populate a picker and choose one themselves.

use k8s_openapi::api::core::v1::Node;
use kube::api::{Api, ListParams};
use kube::Client;
use serde::Serialize;
use std::collections::BTreeMap;

/// Nodes get this label from whatever host-prep step installs the VMM
/// tooling and runs the `ephemera-kube` DaemonSet — see the sibling
/// Ephemera repo's `deploy/k8s/README.md`.
pub const EPHEMERA_CAPABLE_LABEL: &str = "ragnarok.io/ephemera-capable";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EphemeraNodeInfo {
    pub name: String,
    pub ready: bool,
    pub labels: BTreeMap<String, String>,
}

fn node_is_ready(node: &Node) -> bool {
    node.status
        .as_ref()
        .and_then(|s| s.conditions.as_ref())
        .map(|conds| {
            conds
                .iter()
                .any(|c| c.type_ == "Ready" && c.status == "True")
        })
        .unwrap_or(false)
}

pub async fn list_ephemera_capable_nodes(
    client: Client,
) -> Result<Vec<EphemeraNodeInfo>, kube::Error> {
    let api: Api<Node> = Api::all(client);
    let nodes = api.list(&ListParams::default()).await?.items;
    Ok(nodes
        .into_iter()
        .filter(|n| {
            n.metadata
                .labels
                .as_ref()
                .and_then(|l| l.get(EPHEMERA_CAPABLE_LABEL))
                .map(|v| v == "true")
                .unwrap_or(false)
        })
        .map(|n| EphemeraNodeInfo {
            name: n.metadata.name.clone().unwrap_or_default(),
            ready: node_is_ready(&n),
            labels: n
                .metadata
                .labels
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect(),
        })
        .collect())
}
