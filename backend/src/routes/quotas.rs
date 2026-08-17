// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceQuota {
    pub id: String,
    pub scope_type: String,
    pub scope_value: String,
    pub max_vms: Option<i64>,
    pub max_cpu_cores: Option<i64>,
    pub max_memory_gb: Option<i64>,
    pub max_storage_gb: Option<i64>,
    pub max_snp_vms: Option<i64>,
    pub max_confidential_vcpu: Option<i64>,
    pub max_gpu_confidential_pods: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuotaRequest {
    pub scope_type: String,
    pub scope_value: String,
    pub max_vms: Option<i64>,
    pub max_cpu_cores: Option<i64>,
    pub max_memory_gb: Option<i64>,
    pub max_storage_gb: Option<i64>,
    pub max_snp_vms: Option<i64>,
    pub max_confidential_vcpu: Option<i64>,
    pub max_gpu_confidential_pods: Option<i64>,
}

/// List all resource quotas (admin only)
pub async fn list_quotas(
    State(state): State<AppState>,
) -> Result<Json<Vec<ResourceQuota>>, AppError> {
    let rows = sqlx::query_as::<_, QuotaRow>(
        "SELECT id, scope_type, scope_value, max_vms, max_cpu_cores, max_memory_gb, max_storage_gb,
                max_snp_vms, max_confidential_vcpu, max_gpu_confidential_pods, created_at
         FROM resource_quotas ORDER BY scope_type, scope_value",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list quotas: {}", e)))?;

    Ok(Json(
        rows.into_iter()
            .map(|r| ResourceQuota {
                id: r.id,
                scope_type: r.scope_type,
                scope_value: r.scope_value,
                max_vms: r.max_vms,
                max_cpu_cores: r.max_cpu_cores,
                max_memory_gb: r.max_memory_gb,
                max_storage_gb: r.max_storage_gb,
                max_snp_vms: r.max_snp_vms,
                max_confidential_vcpu: r.max_confidential_vcpu,
                max_gpu_confidential_pods: r.max_gpu_confidential_pods,
                created_at: r.created_at,
            })
            .collect(),
    ))
}

/// Create or update a resource quota (admin only)
pub async fn create_quota(
    State(state): State<AppState>,
    Json(payload): Json<CreateQuotaRequest>,
) -> Result<(StatusCode, Json<ResourceQuota>), AppError> {
    if !["namespace", "user"].contains(&payload.scope_type.as_str()) {
        return Err(AppError::ValidationError(
            "scope_type must be 'namespace' or 'user'".to_string(),
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT OR REPLACE INTO resource_quotas (id, scope_type, scope_value, max_vms, max_cpu_cores, max_memory_gb, max_storage_gb,
         max_snp_vms, max_confidential_vcpu, max_gpu_confidential_pods, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&id)
    .bind(&payload.scope_type)
    .bind(&payload.scope_value)
    .bind(payload.max_vms)
    .bind(payload.max_cpu_cores)
    .bind(payload.max_memory_gb)
    .bind(payload.max_storage_gb)
    .bind(payload.max_snp_vms)
    .bind(payload.max_confidential_vcpu)
    .bind(payload.max_gpu_confidential_pods)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to create quota: {}", e)))?;

    Ok((
        StatusCode::CREATED,
        Json(ResourceQuota {
            id,
            scope_type: payload.scope_type,
            scope_value: payload.scope_value,
            max_vms: payload.max_vms,
            max_cpu_cores: payload.max_cpu_cores,
            max_memory_gb: payload.max_memory_gb,
            max_storage_gb: payload.max_storage_gb,
            max_snp_vms: payload.max_snp_vms,
            max_confidential_vcpu: payload.max_confidential_vcpu,
            max_gpu_confidential_pods: payload.max_gpu_confidential_pods,
            created_at: now,
        }),
    ))
}

/// Delete a resource quota (admin only)
pub async fn delete_quota(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM resource_quotas WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete quota: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Quota '{}' not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(sqlx::FromRow)]
struct QuotaRow {
    id: String,
    scope_type: String,
    scope_value: String,
    max_vms: Option<i64>,
    max_cpu_cores: Option<i64>,
    max_memory_gb: Option<i64>,
    max_storage_gb: Option<i64>,
    max_snp_vms: Option<i64>,
    max_confidential_vcpu: Option<i64>,
    max_gpu_confidential_pods: Option<i64>,
    created_at: String,
}
