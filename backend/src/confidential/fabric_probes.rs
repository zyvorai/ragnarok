// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Cluster probes for confidential fabric readiness (CoCo, RuntimeClasses, SPIRE).

use k8s_openapi::api::core::v1::Namespace;
use k8s_openapi::api::node::v1::RuntimeClass;
use kube::api::{Api, ListParams};
use kube::Client;
use serde::Serialize;

const COCO_NAMESPACE: &str = "coco-system";
const PROBED_RUNTIME_CLASSES: &[&str] = &[
    "kata-clh-snp",
    "kata-clh-tdx",
    "kata-clh-gpu-snp",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CocoProbe {
    pub status: String,
    pub namespace_exists: bool,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeClassProbe {
    pub name: String,
    pub present: bool,
    pub handler: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FabricProbeResult {
    pub coco: CocoProbe,
    pub runtime_classes: Vec<RuntimeClassProbe>,
}

pub async fn probe_cluster(client: Option<&Client>) -> FabricProbeResult {
    let Some(client) = client else {
        return FabricProbeResult {
            coco: CocoProbe {
                status: "unknown".into(),
                namespace_exists: false,
                hint: "No cluster client — apply ./scripts/install-confidential-kata.sh".into(),
            },
            runtime_classes: PROBED_RUNTIME_CLASSES
                .iter()
                .map(|n| RuntimeClassProbe {
                    name: (*n).into(),
                    present: false,
                    handler: None,
                })
                .collect(),
        };
    };

    let coco = probe_coco(client).await;
    let runtime_classes = probe_runtime_classes(client).await;
    FabricProbeResult {
        coco,
        runtime_classes,
    }
}

async fn probe_coco(client: &Client) -> CocoProbe {
    let api: Api<Namespace> = Api::all(client.clone());
    let exists = match api.get(COCO_NAMESPACE).await {
        Ok(_) => true,
        Err(kube::Error::Api(e)) if e.code == 404 => false,
        Err(_) => false,
    };
    let status = if exists { "ready" } else { "not_installed" };
    CocoProbe {
        status: status.into(),
        namespace_exists: exists,
        hint: if exists {
            format!("Namespace {COCO_NAMESPACE} present")
        } else {
            "./scripts/install-confidential-kata.sh".into()
        },
    }
}

async fn probe_runtime_classes(client: &Client) -> Vec<RuntimeClassProbe> {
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

    PROBED_RUNTIME_CLASSES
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
