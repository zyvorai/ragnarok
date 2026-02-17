use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::models::{VmMetrics, ClusterMetrics, MetricsQuery};
use crate::AppState;
use crate::error::AppError;

/// Get metrics for a specific VM
pub async fn get_vm_metrics(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(_query): Query<MetricsQuery>,
) -> Result<Json<VmMetrics>, AppError> {
    tracing::info!("Getting metrics for VM: {}", id);

    let metrics = state.metrics_service.get_vm_metrics(&id).await?;

    Ok(Json(metrics))
}

/// Get cluster-wide metrics
pub async fn get_cluster_metrics(
    State(state): State<AppState>,
) -> Result<Json<ClusterMetrics>, AppError> {
    tracing::info!("Getting cluster-wide metrics");

    let metrics = state.metrics_service.get_cluster_metrics().await?;

    Ok(Json(metrics))
}
