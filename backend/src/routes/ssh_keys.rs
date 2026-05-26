// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Extension,
};

use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::services::ssh_key_service::{CreateSshKeyRequest, SshKey, SshKeyService};
use crate::AppState;

/// List SSH keys for the authenticated user
pub async fn list_ssh_keys(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<SshKey>>, AppError> {
    let svc = SshKeyService::new(state.db.clone());
    let keys = svc.list_for_user(&claims.sub).await?;
    Ok(Json(keys))
}

/// Add a new SSH key for the authenticated user
pub async fn create_ssh_key(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateSshKeyRequest>,
) -> Result<(StatusCode, Json<SshKey>), AppError> {
    let svc = SshKeyService::new(state.db.clone());
    let key = svc.create(&claims.sub, payload).await?;
    Ok((StatusCode::CREATED, Json(key)))
}

/// Delete an SSH key for the authenticated user
pub async fn delete_ssh_key(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(key_id): Path<String>,
) -> Result<StatusCode, AppError> {
    let svc = SshKeyService::new(state.db.clone());
    svc.delete(&claims.sub, &key_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
