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
use crate::middleware::cluster::ClusterContext;
use crate::services::auth_service::Claims;
use crate::services::gitops_sync_service::GitopsSyncService;
use crate::services::gitops_vm_sync_service::GitopsVmSyncService;
use crate::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct GitopsRepository {
    pub id: String,
    pub name: String,
    pub repo_url: String,
    pub branch: String,
    pub path: String,
    pub cluster_id: Option<String>,
    pub tool: String,
    pub last_sync_status: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateGitopsRepositoryRequest {
    pub name: String,
    pub repo_url: String,
    pub branch: Option<String>,
    pub path: Option<String>,
    pub cluster_id: Option<String>,
    pub tool: Option<String>,
    /// Personal access token for private HTTPS repos (stored in DB; not returned on GET).
    pub auth_token: Option<String>,
}

pub async fn list_gitops_repositories(
    State(state): State<AppState>,
) -> Result<Json<Vec<GitopsRepository>>, AppError> {
    let rows = sqlx::query_as::<_, GitopsRow>(
        "SELECT id, name, repo_url, branch, path, cluster_id, tool, last_sync_status, created_at, updated_at FROM gitops_repositories ORDER BY name",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list GitOps repositories: {}", e)))?;

    Ok(Json(rows.into_iter().map(|r| r.into()).collect()))
}

pub async fn get_gitops_repository(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitopsRepository>, AppError> {
    let row = sqlx::query_as::<_, GitopsRow>(
        "SELECT id, name, repo_url, branch, path, cluster_id, tool, last_sync_status, created_at, updated_at FROM gitops_repositories WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to load GitOps repository: {}", e)))?;

    match row {
        Some(r) => Ok(Json(r.into())),
        None => Err(AppError::NotFound(format!(
            "GitOps repository '{}' not found",
            id
        ))),
    }
}

pub async fn create_gitops_repository(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateGitopsRepositoryRequest>,
) -> Result<(StatusCode, Json<GitopsRepository>), AppError> {
    crate::routes::validate_k8s_name(&payload.name, "Repository name")?;

    let tool = payload.tool.clone().unwrap_or_else(|| "flux".to_string());
    if tool != "flux" && tool != "argocd" {
        return Err(AppError::ValidationError(
            "tool must be 'flux' or 'argocd'".to_string(),
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let branch = payload.branch.clone().unwrap_or_else(|| "main".to_string());
    let path = payload
        .path
        .clone()
        .unwrap_or_else(|| "manifests".to_string());
    let cluster_id = payload.cluster_id.clone().filter(|s| !s.is_empty());

    if let Some(ref cid) = cluster_id {
        let exists: (i64,) = sqlx::query_as("SELECT COUNT(1) FROM clusters WHERE id = ?")
            .bind(cid)
            .fetch_one(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to validate cluster: {}", e)))?;
        if exists.0 == 0 {
            return Err(AppError::ValidationError(format!(
                "cluster_id '{}' does not match a registered cluster",
                cid
            )));
        }
    }

    sqlx::query(
        "INSERT INTO gitops_repositories (id, name, repo_url, branch, path, cluster_id, tool, last_sync_status, auth_token, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&payload.name)
    .bind(&payload.repo_url)
    .bind(&branch)
    .bind(&path)
    .bind(&cluster_id)
    .bind(&tool)
    .bind("pending")
    .bind(&payload.auth_token)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("UNIQUE") {
            AppError::Conflict(format!("GitOps repository '{}' already exists", payload.name))
        } else {
            AppError::Internal(format!("Failed to create GitOps repository: {}", e))
        }
    })?;

    tracing::info!(
        "GitOps repository {} registered by {}",
        payload.name,
        claims.username
    );

    Ok((
        StatusCode::CREATED,
        Json(GitopsRepository {
            id,
            name: payload.name,
            repo_url: payload.repo_url,
            branch,
            path,
            cluster_id,
            tool,
            last_sync_status: Some("pending".to_string()),
            created_at: now.clone(),
            updated_at: now,
        }),
    ))
}

pub async fn delete_gitops_repository(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let r = sqlx::query("DELETE FROM gitops_repositories WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete GitOps repository: {}", e)))?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound(format!(
            "GitOps repository '{}' not found",
            id
        )));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
pub struct GitopsSyncStatusResponse {
    pub repository_id: String,
    pub last_sync_status: String,
}

/// Probe Flux GitRepository or Argo CD Application and persist sync status.
pub async fn refresh_gitops_sync_status(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<GitopsSyncStatusResponse>, AppError> {
    let row = sqlx::query_as::<_, GitopsRow>(
        "SELECT id, name, repo_url, branch, path, cluster_id, tool, last_sync_status, created_at, updated_at FROM gitops_repositories WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let repo =
        row.ok_or_else(|| AppError::NotFound(format!("GitOps repository '{}' not found", id)))?;

    let cluster_id = cluster.0.as_deref().or(repo.cluster_id.as_deref());
    let client = state.cluster_manager.get_client(cluster_id).await?;
    let status = GitopsSyncService::refresh_status(client, &repo.tool, &repo.name).await?;
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query("UPDATE gitops_repositories SET last_sync_status = ?, updated_at = ? WHERE id = ?")
        .bind(&status)
        .bind(&now)
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let log_id = uuid::Uuid::new_v4().to_string();
    let _ = sqlx::query(
        "INSERT INTO gitops_sync_log (id, repository_id, status, message, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&log_id)
    .bind(&id)
    .bind(&status)
    .bind(format!("Refreshed via {}", repo.tool))
    .bind(&now)
    .execute(&state.db)
    .await;

    Ok(Json(GitopsSyncStatusResponse {
        repository_id: id,
        last_sync_status: status,
    }))
}

#[derive(Debug, Clone, Serialize)]
pub struct GitopsSyncLogEntry {
    pub id: String,
    pub repository_id: String,
    pub status: String,
    pub message: Option<String>,
    pub created_at: String,
}

pub async fn list_gitops_sync_log(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<GitopsSyncLogEntry>>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, String)>(
        "SELECT id, repository_id, status, message, created_at FROM gitops_sync_log WHERE repository_id = ? ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(
                |(id, repository_id, status, message, created_at)| GitopsSyncLogEntry {
                    id,
                    repository_id,
                    status,
                    message,
                    created_at,
                },
            )
            .collect(),
    ))
}

#[derive(sqlx::FromRow)]
struct GitopsRow {
    id: String,
    name: String,
    repo_url: String,
    branch: String,
    path: String,
    cluster_id: Option<String>,
    tool: String,
    last_sync_status: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ReconcileQuery {
    pub dry_run: Option<bool>,
    pub prune: Option<bool>,
}

/// Compare Git VM manifests vs cluster state.
pub async fn gitops_drift_report(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::services::gitops_vm_sync_service::GitopsDriftReport>, AppError> {
    let svc = GitopsVmSyncService::new(state.cluster_manager.clone(), state.db.clone());
    Ok(Json(svc.drift_report(&id).await?))
}

/// List VirtualMachine manifests discovered in the GitOps repo path.
pub async fn list_gitops_manifests(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<crate::services::gitops_vm_sync_service::GitopsVmManifest>>, AppError> {
    let svc = GitopsVmSyncService::new(state.cluster_manager.clone(), state.db.clone());
    Ok(Json(svc.list_manifests(&id).await?))
}

/// Apply VM manifests from Git (git-as-source reconcile).
pub async fn reconcile_gitops_repository(
    State(state): State<AppState>,
    Path(id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<ReconcileQuery>,
) -> Result<Json<crate::services::gitops_vm_sync_service::GitopsReconcileResult>, AppError> {
    let svc = GitopsVmSyncService::new(state.cluster_manager.clone(), state.db.clone());
    Ok(Json(
        svc.reconcile_repository(&id, q.dry_run.unwrap_or(false), q.prune.unwrap_or(false))
            .await?,
    ))
}

#[derive(Debug, Clone, Serialize)]
pub struct GitopsVmReconcileLogEntry {
    pub id: String,
    pub vm_name: String,
    pub namespace: String,
    pub action: String,
    pub status: String,
    pub message: Option<String>,
    pub created_at: String,
}

pub async fn list_gitops_vm_reconcile_log(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<GitopsVmReconcileLogEntry>>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, Option<String>, String)>(
        "SELECT id, vm_name, namespace, action, status, message, created_at FROM gitops_vm_reconcile WHERE repository_id = ? ORDER BY created_at DESC LIMIT 100",
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(
                |(id, vm_name, namespace, action, status, message, created_at)| {
                    GitopsVmReconcileLogEntry {
                        id,
                        vm_name,
                        namespace,
                        action,
                        status,
                        message,
                        created_at,
                    }
                },
            )
            .collect(),
    ))
}

impl From<GitopsRow> for GitopsRepository {
    fn from(r: GitopsRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            repo_url: r.repo_url,
            branch: r.branch,
            path: r.path,
            cluster_id: r.cluster_id,
            tool: r.tool,
            last_sync_status: r.last_sync_status,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
