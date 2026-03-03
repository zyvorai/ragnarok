use axum::{
    extract::{Path, State},
    response::Json,
};

use crate::error::AppError;
use crate::models::{ClusterMetrics, VmMetrics};
use crate::AppState;

/// Get metrics for a specific VM
pub async fn get_vm_metrics(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<VmMetrics>, AppError> {
    tracing::debug!("Getting metrics for VM: {}", id);

    let metrics = state.metrics_service.get_vm_metrics(&id).await?;

    tracing::debug!(
        "VM {} metrics: cpu={:.1}% mem={}/{}B estimated={}",
        id, metrics.cpu_usage_percent, metrics.memory_usage_bytes, metrics.memory_total_bytes, metrics.is_estimated
    );
    Ok(Json(metrics))
}

/// Get cluster-wide metrics
pub async fn get_cluster_metrics(
    State(state): State<AppState>,
) -> Result<Json<ClusterMetrics>, AppError> {
    tracing::debug!("Getting cluster-wide metrics");

    let metrics = state.metrics_service.get_cluster_metrics().await?;

    tracing::debug!(
        "Cluster metrics: total_vms={} running={} cpu={:.1}% mem={:.1}% estimated={}",
        metrics.total_vms, metrics.running_vms, metrics.cpu_usage_percent, metrics.memory_usage_percent, metrics.is_estimated
    );
    Ok(Json(metrics))
}
