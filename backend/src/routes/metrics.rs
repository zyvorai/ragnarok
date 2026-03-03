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

    Ok(Json(metrics))
}

/// Get cluster-wide metrics
pub async fn get_cluster_metrics(
    State(state): State<AppState>,
) -> Result<Json<ClusterMetrics>, AppError> {
    tracing::debug!("Getting cluster-wide metrics");

    let metrics = state.metrics_service.get_cluster_metrics().await?;

    Ok(Json(metrics))
}
