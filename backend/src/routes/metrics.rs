// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    response::Json,
    Extension,
};

use crate::error::AppError;
use crate::middleware::cluster::ClusterContext;
use crate::routes::{cluster_opt, namespace_scope_for_claims};
use crate::models::{ClusterMetrics, VmMetrics};
use crate::services::incident_service::{IncidentReport, IncidentService};
use crate::services::metrics_service::CapacityForecast;
use crate::services::auth_service::Claims;
use crate::AppState;

/// Get metrics for a specific VM
pub async fn get_vm_metrics(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<VmMetrics>, AppError> {
    let (_namespace, name) =
        crate::routes::parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let metrics = state.metrics_service.get_vm_metrics(&name).await?;

    Ok(Json(metrics))
}

/// Get cluster-wide metrics
pub async fn get_cluster_metrics(
    State(state): State<AppState>,
) -> Result<Json<ClusterMetrics>, AppError> {
    let metrics = state.metrics_service.get_cluster_metrics().await?;

    Ok(Json(metrics))
}

/// Get capacity forecast for planning
pub async fn get_capacity_forecast(
    State(state): State<AppState>,
) -> Result<Json<CapacityForecast>, AppError> {
    let forecast = state
        .metrics_service
        .get_capacity_forecast(&state.config.default_namespace)
        .await?;
    Ok(Json(forecast))
}

/// Get active incident report
pub async fn get_incidents(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<IncidentReport>, AppError> {
    let scope = namespace_scope_for_claims(&claims, &state.config.default_namespace);
    let svc = IncidentService::new(state.cluster_manager.clone());
    let report = svc
        .detect_incidents(cluster_opt(&cluster), scope)
        .await?;

    Ok(Json(report))
}
