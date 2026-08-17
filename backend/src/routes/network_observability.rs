// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Aggregated pod network + optional Cilium/Hubble-style metrics from Prometheus.
use axum::{
    extract::{Query, State},
    response::Json,
};
use serde::Serialize;

use crate::error::AppError;
use crate::services::metrics_service::PromInstantSample;
use crate::AppState;

#[derive(Debug, serde::Deserialize)]
pub struct NetObsQuery {
    /// When set, adds `namespace` matchers to pod-level queries (validated).
    pub namespace: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LabeledSeries {
    pub query: String,
    pub samples: Vec<PromInstantSample>,
}

#[derive(Debug, Serialize)]
pub struct NetworkObservabilityAggregates {
    pub namespace_filter: Option<String>,
    pub pod_traffic_receive: LabeledSeries,
    pub pod_traffic_transmit: LabeledSeries,
    pub cilium_forward: LabeledSeries,
    pub hubble_flows: LabeledSeries,
    pub notes: &'static str,
}

fn ns_matcher(ns: &str) -> Result<String, AppError> {
    let _ = crate::services::MetricsService::validate_promql_label(ns)?;
    Ok(ns.to_string())
}

/// Runs a small set of PromQL queries and returns labeled vectors (sidecar / CNI metrics when scraped).
pub async fn network_observability_aggregates(
    State(state): State<AppState>,
    Query(q): Query<NetObsQuery>,
) -> Result<Json<NetworkObservabilityAggregates>, AppError> {
    let ns_filter = if let Some(ref n) = q.namespace {
        Some(ns_matcher(n)?)
    } else {
        None
    };

    let recv_q = if let Some(ref n) = ns_filter {
        format!(
            "topk(25, sum(rate(container_network_receive_bytes_total{{namespace=\"{n}\"}}[5m])) by (namespace,pod))"
        )
    } else {
        "topk(25, sum(rate(container_network_receive_bytes_total[5m])) by (namespace,pod))"
            .to_string()
    };

    let tx_q = if let Some(ref n) = ns_filter {
        format!(
            "topk(25, sum(rate(container_network_transmit_bytes_total{{namespace=\"{n}\"}}[5m])) by (namespace,pod))"
        )
    } else {
        "topk(25, sum(rate(container_network_transmit_bytes_total[5m])) by (namespace,pod))"
            .to_string()
    };

    let cilium_q = if let Some(ref n) = ns_filter {
        format!(
            "topk(25, sum(rate(cilium_forward_count_total{{destination_k8s_namespace=\"{n}\"}}[5m])) by (destination_k8s_namespace,destination_k8s_pod))"
        )
    } else {
        "topk(25, sum(rate(cilium_forward_count_total[5m])) by (destination_k8s_namespace,destination_k8s_pod))"
            .to_string()
    };

    let hubble_q = if let Some(ref n) = ns_filter {
        format!(
            "topk(25, sum(rate(hubble_flows_processed_total{{namespace=\"{n}\"}}[5m])) by (namespace,pod))"
        )
    } else {
        "topk(25, sum(rate(hubble_flows_processed_total[5m])) by (namespace,pod))".to_string()
    };

    let recv = state
        .metrics_service
        .query_instant_vector(&recv_q)
        .await
        .unwrap_or_default();
    let tx = state
        .metrics_service
        .query_instant_vector(&tx_q)
        .await
        .unwrap_or_default();
    let cil = state
        .metrics_service
        .query_instant_vector(&cilium_q)
        .await
        .unwrap_or_default();
    let hub = state
        .metrics_service
        .query_instant_vector(&hubble_q)
        .await
        .unwrap_or_default();

    Ok(Json(NetworkObservabilityAggregates {
        namespace_filter: ns_filter,
        pod_traffic_receive: LabeledSeries {
            query: recv_q,
            samples: recv,
        },
        pod_traffic_transmit: LabeledSeries {
            query: tx_q,
            samples: tx,
        },
        cilium_forward: LabeledSeries {
            query: cilium_q,
            samples: cil,
        },
        hubble_flows: LabeledSeries {
            query: hubble_q,
            samples: hub,
        },
        notes: "Series are from Prometheus instant queries. Empty series usually mean the metric is not scraped (e.g. no Cilium/Hubble exporter). This is not a substitute for Hubble UI or Cilium flow logs.",
    }))
}
