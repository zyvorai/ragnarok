use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::models::{VmMetrics, ClusterMetrics, MetricsQuery};

pub async fn get_vm_metrics(
    Path(id): Path<String>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<VmMetrics>, (StatusCode, Json<Value>)> {
    tracing::info!("Getting metrics for VM: {}", id);

    // TODO: Implement actual metrics fetching from Prometheus

    let metrics = VmMetrics {
        vm_id: id,
        cpu_usage_percent: 45.2,
        memory_usage_bytes: 3_221_225_472, // ~3GB
        memory_total_bytes: 4_294_967_296, // 4GB
        disk_read_bytes: 1_048_576_000,
        disk_write_bytes: 524_288_000,
        network_rx_bytes: 104_857_600,
        network_tx_bytes: 52_428_800,
        timestamp: chrono::Utc::now(),
    };

    Ok(Json(metrics))
}

pub async fn get_cluster_metrics() -> Result<Json<ClusterMetrics>, (StatusCode, Json<Value>)> {
    tracing::info!("Getting cluster-wide metrics");

    // TODO: Implement actual cluster metrics from Prometheus

    let metrics = ClusterMetrics {
        total_vms: 15,
        running_vms: 12,
        total_cpu_cores: 64,
        total_memory_gb: 256,
        cpu_usage_percent: 42.5,
        memory_usage_percent: 67.8,
        timestamp: chrono::Utc::now(),
    };

    Ok(Json(metrics))
}
