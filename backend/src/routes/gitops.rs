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
        None => Err(AppError::NotFound(format!("GitOps repository '{}' not found", id))),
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
    let path = payload.path.clone().unwrap_or_else(|| "manifests".to_string());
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
        "INSERT INTO gitops_repositories (id, name, repo_url, branch, path, cluster_id, tool, last_sync_status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&payload.name)
    .bind(&payload.repo_url)
    .bind(&branch)
    .bind(&path)
    .bind(&cluster_id)
    .bind(&tool)
    .bind("pending")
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

    tracing::info!("GitOps repository {} registered by {}", payload.name, claims.username);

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
        return Err(AppError::NotFound(format!("GitOps repository '{}' not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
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
