// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::middleware::permissions::check_permission;
use crate::middleware::permissions::Permission;
use crate::services::auth_service::Claims;
use crate::services::auth_service::SessionRow;
use crate::AppState;

fn session_row_to_info(r: SessionRow) -> SessionInfo {
    SessionInfo {
        id: r.id,
        user_id: r.user_id,
        username: r.username,
        created_at: r.created_at,
        expires_at: r.expires_at,
        revoked_at: r.revoked_at,
        last_used_at: r.last_used_at,
        client_ip: r.client_ip,
        current: false,
    }
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub created_at: String,
    pub expires_at: String,
    pub revoked_at: Option<String>,
    pub last_used_at: Option<String>,
    pub client_ip: String,
    pub current: bool,
}

#[derive(Debug, Deserialize)]
pub struct ListSessionsQuery {
    pub username: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RevokeSessionRequest {
    pub session_id: Option<String>,
    pub username: Option<String>,
    pub revoke_all: Option<bool>,
}

/// List active sessions for the current user (or for another user when admin).
pub async fn list_sessions(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(query): Query<ListSessionsQuery>,
) -> Result<Json<Vec<SessionInfo>>, AppError> {
    let (user_id, username) = if let Some(ref target) = query.username {
        if target != &claims.username {
            check_permission(&claims, Permission::UserManage)?;
        }
        let uid = state.auth_service.user_id_for_username(target).await?;
        (uid, target.clone())
    } else {
        (claims.sub.clone(), claims.username.clone())
    };
    let rows = state
        .auth_service
        .list_sessions_for_user(&user_id, &username)
        .await?;
    Ok(Json(rows.into_iter().map(session_row_to_info).collect()))
}

/// Revoke a session (own session, or admin revokes by id / all for user).
pub async fn revoke_session(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<RevokeSessionRequest>,
) -> Result<Json<Value>, AppError> {
    if payload.revoke_all == Some(true) {
        let target = payload.username.as_deref().unwrap_or(&claims.username);
        if target != claims.username {
            check_permission(&claims, Permission::UserManage)?;
        }
        let count = state.auth_service.revoke_all_sessions(target).await?;
        return Ok(Json(json!({ "revoked": count })));
    }

    let session_id = payload
        .session_id
        .ok_or_else(|| AppError::ValidationError("session_id required".to_string()))?;

    state
        .auth_service
        .revoke_session(&session_id, &claims.sub, &claims.username, &claims.role)
        .await?;

    Ok(Json(json!({ "revoked": session_id })))
}

/// Admin: list sessions for any user by username.
pub async fn list_user_sessions(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(username): Path<String>,
) -> Result<Json<Vec<SessionInfo>>, AppError> {
    check_permission(&claims, Permission::UserManage)?;
    let user_id = state.auth_service.user_id_for_username(&username).await?;
    let rows = state
        .auth_service
        .list_sessions_for_user(&user_id, &username)
        .await?;
    Ok(Json(rows.into_iter().map(session_row_to_info).collect()))
}
