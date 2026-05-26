// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotSchedule {
    pub id: String,
    pub vm_name: String,
    pub namespace: String,
    pub cron_expression: String,
    pub retention_count: i64,
    pub last_run: Option<String>,
    pub next_run: Option<String>,
    pub enabled: bool,
    pub cluster_id: Option<String>,
    pub created_by: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSnapshotScheduleRequest {
    pub vm_name: String,
    pub namespace: Option<String>,
    pub cron_expression: String,
    pub retention_count: Option<i64>,
    pub cluster_id: Option<String>,
}

pub async fn list_snapshot_schedules(
    State(state): State<AppState>,
) -> Result<Json<Vec<SnapshotSchedule>>, AppError> {
    let rows = sqlx::query_as::<_, ScheduleRow>(
        "SELECT id, vm_name, namespace, cron_expression, retention_count, last_run, next_run, enabled, cluster_id, created_by, created_at FROM snapshot_schedules ORDER BY created_at DESC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

pub async fn create_snapshot_schedule(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateSnapshotScheduleRequest>,
) -> Result<(StatusCode, Json<SnapshotSchedule>), AppError> {
    crate::routes::validate_k8s_name(&payload.vm_name, "VM name")?;
    if payload.cron_expression.split_whitespace().count() < 5 {
        return Err(AppError::ValidationError(
            "cron_expression must have at least 5 fields (e.g. '0 2 * * *')".into(),
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let namespace = payload
        .namespace
        .clone()
        .unwrap_or_else(|| state.config.default_namespace.clone());
    let retention = payload.retention_count.unwrap_or(3).clamp(1, 100);

    sqlx::query(
        "INSERT INTO snapshot_schedules (id, vm_name, namespace, cron_expression, retention_count, enabled, cluster_id, created_by, created_at)
         VALUES (?, ?, ?, ?, ?, 1, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&payload.vm_name)
    .bind(&namespace)
    .bind(&payload.cron_expression)
    .bind(retention)
    .bind(&payload.cluster_id)
    .bind(&claims.username)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(SnapshotSchedule {
            id,
            vm_name: payload.vm_name,
            namespace,
            cron_expression: payload.cron_expression,
            retention_count: retention,
            last_run: None,
            next_run: None,
            enabled: true,
            cluster_id: payload.cluster_id,
            created_by: Some(claims.username),
            created_at: now,
        }),
    ))
}

pub async fn delete_snapshot_schedule(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let r = sqlx::query("DELETE FROM snapshot_schedules WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Schedule '{}' not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(sqlx::FromRow)]
struct ScheduleRow {
    id: String,
    vm_name: String,
    namespace: String,
    cron_expression: String,
    retention_count: i64,
    last_run: Option<String>,
    next_run: Option<String>,
    enabled: i32,
    cluster_id: Option<String>,
    created_by: Option<String>,
    created_at: String,
}

impl From<ScheduleRow> for SnapshotSchedule {
    fn from(r: ScheduleRow) -> Self {
        Self {
            id: r.id,
            vm_name: r.vm_name,
            namespace: r.namespace,
            cron_expression: r.cron_expression,
            retention_count: r.retention_count,
            last_run: r.last_run,
            next_run: r.next_run,
            enabled: r.enabled != 0,
            cluster_id: r.cluster_id,
            created_by: r.created_by,
            created_at: r.created_at,
        }
    }
}
