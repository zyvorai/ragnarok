// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Built-in monitoring dashboard catalog (v0.6.0).

use axum::{
    extract::{Path, State},
    response::Json,
};
use serde::Serialize;

use crate::error::AppError;
use crate::intelligence::types::DashboardCatalogEntry;
use crate::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardListResponse {
    pub grafana_url: Option<String>,
    pub dashboards: Vec<DashboardCatalogEntry>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardDetailResponse {
    pub dashboard: DashboardCatalogEntry,
    pub grafana_embed_url: Option<String>,
    pub sample_json: Option<serde_json::Value>,
}

pub(crate) fn catalog() -> Vec<DashboardCatalogEntry> {
    vec![
        DashboardCatalogEntry {
            id: "cluster-capacity".into(),
            title: "Cluster capacity".into(),
            description: "CPU, memory, and pod count trends".into(),
            category: "cluster".into(),
            prometheus_queries: vec![
                "sum(rate(container_cpu_usage_seconds_total[5m]))".into(),
                "sum(container_memory_working_set_bytes)".into(),
                "count(kube_pod_info)".into(),
            ],
            grafana_path: Some("/d/ragnarok-cluster".into()),
        },
        DashboardCatalogEntry {
            id: "confidential-fabric".into(),
            title: "Confidential fabric".into(),
            description: "TEE workloads, attestation events, GPU pool pods".into(),
            category: "confidential".into(),
            prometheus_queries: vec![
                "count(kube_node_labels{label_node_kubernetes_io_sev_snp=\"true\"})".into(),
                "count(kube_pod_labels{label_ragnarok_zyvor_dev_runtime_pool=~\".*gpu.*\"})".into(),
            ],
            grafana_path: Some("/d/ragnarok-confidential".into()),
        },
        DashboardCatalogEntry {
            id: "kubevirt-vms".into(),
            title: "KubeVirt VMs".into(),
            description: "Running VMI count and migration activity".into(),
            category: "kubevirt".into(),
            prometheus_queries: vec![
                "count(kubevirt_vmi_phase_count{phase=\"Running\"})".into(),
                "sum(rate(kubevirt_vmi_migration_data_processed_bytes[5m]))".into(),
            ],
            grafana_path: Some("/d/ragnarok-kubevirt".into()),
        },
    ]
}

pub async fn list_dashboards(
    State(state): State<AppState>,
) -> Result<Json<DashboardListResponse>, AppError> {
    Ok(Json(DashboardListResponse {
        grafana_url: state.config.grafana_url.clone(),
        dashboards: catalog(),
    }))
}

pub async fn get_dashboard(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DashboardDetailResponse>, AppError> {
    let dashboard = catalog()
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| AppError::NotFound(format!("Dashboard '{id}' not found")))?;
    let grafana_embed_url = state.config.grafana_url.as_ref().and_then(|base| {
        dashboard
            .grafana_path
            .as_ref()
            .map(|p| format!("{}{}", base.trim_end_matches('/'), p))
    });
    let sample_json = match id.as_str() {
        "confidential-fabric" => Some(serde_json::json!({
            "title": "Ragnarok Confidential Fabric",
            "uid": "ragnarok-confidential",
            "panels": [
                { "title": "SEV-SNP nodes", "targets": [{ "expr": "count(kube_node_labels{label_node_kubernetes_io_sev_snp=\"true\"})" }] },
                { "title": "GPU confidential pods", "targets": [{ "expr": "count(kube_pod_labels{label_ragnarok_zyvor_dev_runtime_pool=~\".*gpu.*\"})" }] }
            ]
        })),
        "cluster-capacity" => Some(serde_json::json!({
            "title": "Ragnarok Cluster Capacity",
            "uid": "ragnarok-cluster",
            "panels": [
                { "title": "CPU usage", "targets": [{ "expr": "sum(rate(container_cpu_usage_seconds_total[5m]))" }] }
            ]
        })),
        _ => None,
    };
    Ok(Json(DashboardDetailResponse {
        dashboard,
        grafana_embed_url,
        sample_json,
    }))
}
