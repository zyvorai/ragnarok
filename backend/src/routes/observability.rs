// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use ::kube::api::ListParams;
use ::kube::Api;
use axum::{extract::State, response::Json};
use k8s_openapi::api::core::v1::Namespace;
use serde::Serialize;

use crate::error::AppError;
use crate::kube;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct MeshNamespaceHit {
    pub namespace: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct ServiceMeshStatus {
    pub istio: Vec<MeshNamespaceHit>,
    pub linkerd: Vec<MeshNamespaceHit>,
    pub scanned_namespaces: usize,
}

#[derive(Debug, Serialize)]
pub struct NetworkObservabilitySummary {
    pub prometheus_url: String,
    pub prometheus_connected: bool,
    pub suggested_queries: Vec<&'static str>,
    pub notes: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ObservabilityOverview {
    pub service_mesh: ServiceMeshStatus,
    pub network: NetworkObservabilitySummary,
}

fn ns_labels(ns: &Namespace) -> Option<&std::collections::BTreeMap<String, String>> {
    ns.metadata.labels.as_ref()
}

fn ns_annotations(ns: &Namespace) -> Option<&std::collections::BTreeMap<String, String>> {
    ns.metadata.annotations.as_ref()
}

/// Heuristic detection of common service meshes from namespace labels/annotations.
pub async fn observability_overview(
    State(state): State<AppState>,
) -> Result<Json<ObservabilityOverview>, AppError> {
    let client = kube::create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<Namespace> = Api::all(client);
    let list = api
        .list(&ListParams::default().limit(500))
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list namespaces: {}", e)))?;

    let mut istio = Vec::new();
    let mut linkerd = Vec::new();
    let scanned = list.items.len();

    for ns in list.items {
        let name = ns.metadata.name.clone().unwrap_or_default();
        let labels = ns_labels(&ns);
        let ann = ns_annotations(&ns);

        if labels.is_some_and(|l| {
            l.contains_key("istio.io/rev")
                || l.get("istio-injection").map(|s| s.as_str()) == Some("enabled")
        }) {
            istio.push(MeshNamespaceHit {
                namespace: name.clone(),
                reason: "istio.io/rev label or istio-injection=enabled".to_string(),
            });
        }

        if ann.is_some_and(|a| a.get("linkerd.io/inject").map(|s| s.as_str()) == Some("enabled"))
            || labels.is_some_and(|l| l.contains_key("linkerd.io/control-plane-ns"))
        {
            linkerd.push(MeshNamespaceHit {
                namespace: name,
                reason: "linkerd.io/inject annotation or linkerd.io/control-plane-ns label"
                    .to_string(),
            });
        }
    }

    Ok(Json(ObservabilityOverview {
        service_mesh: ServiceMeshStatus {
            istio,
            linkerd,
            scanned_namespaces: scanned,
        },
        network: NetworkObservabilitySummary {
            prometheus_url: state.config.prometheus_url.clone(),
            prometheus_connected: state.metrics_service.prometheus_available().await,
            suggested_queries: vec![
                "sum(rate(container_network_receive_bytes_total[5m])) by (namespace)",
                "sum(rate(container_network_transmit_bytes_total[5m])) by (pod)",
            ],
            notes: "Use Grafana or Prometheus UI with these queries for traffic dashboards; Ragnarok does not collect packet flows.",
        },
    }))
}
