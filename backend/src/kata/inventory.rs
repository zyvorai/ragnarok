// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! What the cluster says about Kata: RuntimeClasses, nodes and pods.
//!
//! This reads the Kubernetes API only. It does not look inside nodes, so it
//! cannot tell whether KVM or TEE hardware is present or whether a pod will start.

use k8s_openapi::api::core::v1::Node;
use k8s_openapi::api::node::v1::RuntimeClass;
use kube::api::{Api, ListParams};
use kube::{Client, ResourceExt};
use serde::Serialize;

use super::pools::{node_is_ready, node_matches};
use crate::error::Result;

/// Label kata-deploy puts on nodes it has installed Kata on.
const KATA_NODE_LABEL: &str = "katacontainers.io/kata-runtime";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeClassInfo {
    pub name: String,
    pub handler: String,
    pub node_selector: std::collections::BTreeMap<String, String>,
    pub matching_ready_nodes: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    /// RuntimeClasses whose name or handler starts with `kata`.
    pub runtime_classes: Vec<RuntimeClassInfo>,
    pub ready_nodes: usize,
    pub kata_labelled_nodes: usize,
    pub notes: Vec<String>,
}

pub fn summarise(classes: &[RuntimeClass], nodes: &[Node]) -> Inventory {
    let runtime_classes: Vec<RuntimeClassInfo> = classes
        .iter()
        .filter(|c| c.name_any().starts_with("kata") || c.handler.starts_with("kata"))
        .map(|c| {
            let selector = c
                .scheduling
                .as_ref()
                .and_then(|s| s.node_selector.clone())
                .unwrap_or_default();
            let matching = nodes
                .iter()
                .filter(|n| node_is_ready(n) && node_matches(n, &selector))
                .count();
            RuntimeClassInfo {
                name: c.name_any(),
                handler: c.handler.clone(),
                node_selector: selector,
                matching_ready_nodes: matching,
            }
        })
        .collect();

    let kata_labelled_nodes = nodes
        .iter()
        .filter(|n| n.labels().get(KATA_NODE_LABEL).map(String::as_str) == Some("true"))
        .count();

    let mut notes = Vec::new();
    if runtime_classes.is_empty() {
        notes.push("No Kata RuntimeClass found. Install Kata Containers first.".to_string());
    }
    if runtime_classes.iter().any(|c| c.matching_ready_nodes == 0) {
        notes.push("Some RuntimeClasses match no ready node.".to_string());
    }
    notes.push(
        "Read from the Kubernetes API only: KVM, virtualisation and TEE hardware on nodes are not checked."
            .to_string(),
    );

    Inventory {
        runtime_classes,
        ready_nodes: nodes.iter().filter(|n| node_is_ready(n)).count(),
        kata_labelled_nodes,
        notes,
    }
}

pub async fn inventory(client: Client) -> Result<Inventory> {
    let classes = Api::<RuntimeClass>::all(client.clone())
        .list(&ListParams::default())
        .await?;
    let nodes = Api::<Node>::all(client)
        .list(&ListParams::default())
        .await?;
    Ok(summarise(&classes.items, &nodes.items))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_kata_classes_are_listed() {
        let class = |name: &str, handler: &str| RuntimeClass {
            metadata: kube::api::ObjectMeta {
                name: Some(name.into()),
                ..Default::default()
            },
            handler: handler.into(),
            ..Default::default()
        };
        let inv = summarise(
            &[class("kata-qemu", "kata-qemu"), class("gvisor", "runsc")],
            &[],
        );
        assert_eq!(inv.runtime_classes.len(), 1);
        assert_eq!(inv.runtime_classes[0].matching_ready_nodes, 0);
    }
}
