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

#[derive(Debug, Clone, Serialize)]
pub struct BackupPolicy {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub vm_selector: String,
    pub namespace: String,
    pub s3_endpoint: String,
    pub s3_bucket: String,
    pub s3_region: Option<String>,
    pub schedule_cron: String,
    pub retention_days: i64,
    pub enabled: bool,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateBackupPolicyRequest {
    pub name: String,
    pub description: Option<String>,
    pub vm_selector: Option<String>,
    pub namespace: Option<String>,
    pub s3_endpoint: String,
    pub s3_bucket: String,
    pub s3_region: Option<String>,
    pub schedule_cron: String,
    pub retention_days: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BackupPolicyManifestHint {
    pub policy_id: String,
    pub velero_backup_example: serde_json::Value,
    pub notes: &'static str,
}

pub async fn list_backup_policies(
    State(state): State<AppState>,
) -> Result<Json<Vec<BackupPolicy>>, AppError> {
    let rows = sqlx::query_as::<_, BackupRow>(
        "SELECT id, name, description, vm_selector, namespace, s3_endpoint, s3_bucket, s3_region, schedule_cron, retention_days, enabled, created_by, created_at, updated_at FROM backup_policies ORDER BY name",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list backup policies: {}", e)))?;

    Ok(Json(rows.into_iter().map(|r| r.into()).collect()))
}

pub async fn get_backup_policy(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<BackupPolicy>, AppError> {
    let row = sqlx::query_as::<_, BackupRow>(
        "SELECT id, name, description, vm_selector, namespace, s3_endpoint, s3_bucket, s3_region, schedule_cron, retention_days, enabled, created_by, created_at, updated_at FROM backup_policies WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to load backup policy: {}", e)))?;

    match row {
        Some(r) => Ok(Json(r.into())),
        None => Err(AppError::NotFound(format!("Backup policy '{}' not found", id))),
    }
}

pub async fn create_backup_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateBackupPolicyRequest>,
) -> Result<(StatusCode, Json<BackupPolicy>), AppError> {
    crate::routes::validate_k8s_name(&payload.name, "Policy name")?;

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let namespace = payload
        .namespace
        .clone()
        .unwrap_or_else(|| state.config.default_namespace.clone());
    crate::routes::validate_k8s_name(&namespace, "Namespace")?;
    let vm_selector = payload.vm_selector.clone().unwrap_or_default();
    let retention = payload.retention_days.unwrap_or(7).clamp(1, 3650);

    sqlx::query(
        "INSERT INTO backup_policies (id, name, description, vm_selector, namespace, s3_endpoint, s3_bucket, s3_region, schedule_cron, retention_days, enabled, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&vm_selector)
    .bind(&namespace)
    .bind(&payload.s3_endpoint)
    .bind(&payload.s3_bucket)
    .bind(&payload.s3_region)
    .bind(&payload.schedule_cron)
    .bind(retention)
    .bind(&claims.username)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("UNIQUE") {
            AppError::Conflict(format!("Backup policy '{}' already exists", payload.name))
        } else {
            AppError::Internal(format!("Failed to create backup policy: {}", e))
        }
    })?;

    Ok((
        StatusCode::CREATED,
        Json(BackupPolicy {
            id,
            name: payload.name,
            description: payload.description,
            vm_selector,
            namespace,
            s3_endpoint: payload.s3_endpoint,
            s3_bucket: payload.s3_bucket,
            s3_region: payload.s3_region,
            schedule_cron: payload.schedule_cron,
            retention_days: retention,
            enabled: true,
            created_by: Some(claims.username),
            created_at: now.clone(),
            updated_at: now,
        }),
    ))
}

pub async fn delete_backup_policy(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let r = sqlx::query("DELETE FROM backup_policies WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete backup policy: {}", e)))?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Backup policy '{}' not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Example Velero Backup CR aligned with this policy (user applies with kubectl).
pub async fn backup_policy_manifest_hint(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<BackupPolicyManifestHint>, AppError> {
    let row = sqlx::query_as::<_, BackupRow>(
        "SELECT id, name, description, vm_selector, namespace, s3_endpoint, s3_bucket, s3_region, schedule_cron, retention_days, enabled, created_by, created_at, updated_at FROM backup_policies WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to load backup policy: {}", e)))?;

    let p: BackupPolicy = match row {
        Some(r) => r.into(),
        None => return Err(AppError::NotFound(format!("Backup policy '{}' not found", id))),
    };

    let example = serde_json::json!({
        "apiVersion": "velero.io/v1",
        "kind": "Backup",
        "metadata": {
            "name": format!("ragnarok-{}", p.name.to_lowercase().replace(' ', "-")),
            "namespace": "velero"
        },
        "spec": {
            "includedNamespaces": [p.namespace],
            "labelSelector": if p.vm_selector.is_empty() { serde_json::Value::Null } else { serde_json::json!(p.vm_selector) },
            "storageLocation": "default",
            "ttl": format!("{}h0m0s", p.retention_days * 24),
            "volumeSnapshotLocations": ["default"]
        },
        "_comment": "Install Velero with S3/MinIO BSL matching this policy's endpoint/bucket; tune includedNamespaces and selectors."
    });

    Ok(Json(BackupPolicyManifestHint {
        policy_id: id,
        velero_backup_example: example,
        notes: "This is a reference manifest. Wire Velero BackupStorageLocation to s3_endpoint/s3_bucket outside Ragnarok.",
    }))
}

#[derive(sqlx::FromRow)]
struct BackupRow {
    id: String,
    name: String,
    description: Option<String>,
    vm_selector: String,
    namespace: String,
    s3_endpoint: String,
    s3_bucket: String,
    s3_region: Option<String>,
    schedule_cron: String,
    retention_days: i64,
    enabled: i32,
    created_by: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<BackupRow> for BackupPolicy {
    fn from(r: BackupRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            vm_selector: r.vm_selector,
            namespace: r.namespace,
            s3_endpoint: r.s3_endpoint,
            s3_bucket: r.s3_bucket,
            s3_region: r.s3_region,
            schedule_cron: r.schedule_cron,
            retention_days: r.retention_days,
            enabled: r.enabled != 0,
            created_by: r.created_by,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
