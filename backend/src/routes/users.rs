// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::AppError;
use crate::middleware::permissions::sanitize_extra_permissions_csv;
use crate::models::Role;

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub email: String,
    pub role: String,
    pub allowed_namespaces: String,
    pub extra_permissions: String,
    pub custom_role_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub role: String,
    pub allowed_namespaces: Option<String>,
    /// Comma-separated permission IDs (e.g. vm_delete,settings_admin).
    pub extra_permissions: Option<String>,
    pub custom_role_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub email: Option<String>,
    pub role: Option<String>,
    pub allowed_namespaces: Option<String>,
    pub extra_permissions: Option<String>,
    pub custom_role_id: Option<String>,
}

fn row_to_info(r: UserRow) -> UserInfo {
    UserInfo {
        id: r.id,
        username: r.username,
        email: r.email,
        role: r.role,
        allowed_namespaces: r.allowed_namespaces,
        extra_permissions: r.extra_permissions,
        custom_role_id: r.custom_role_id.filter(|s| !s.is_empty()),
        created_at: r.created_at,
    }
}

/// List all users (admin only)
pub async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<UserInfo>>, AppError> {
    let rows = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, role, allowed_namespaces, extra_permissions, custom_role_id, created_at FROM users ORDER BY username",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list users: {}", e)))?;

    Ok(Json(rows.into_iter().map(row_to_info).collect()))
}

/// Get a single user (admin only)
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<UserInfo>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, role, allowed_namespaces, extra_permissions, custom_role_id, created_at FROM users WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

    match row {
        Some(r) => Ok(Json(row_to_info(r))),
        None => Err(AppError::NotFound(format!("User '{}' not found", id))),
    }
}

/// Create a new user (admin only)
pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserInfo>), AppError> {
    if payload.username.is_empty() || payload.username.len() > 256 {
        return Err(AppError::ValidationError(
            "Username must be 1-256 characters".to_string(),
        ));
    }
    if payload.password.len() < 8 {
        return Err(AppError::ValidationError(
            "Password must be at least 8 characters".to_string(),
        ));
    }
    let role = payload.role.to_lowercase();
    if !["admin", "developer", "viewer"].contains(&role.as_str()) {
        return Err(AppError::ValidationError(
            "Role must be admin, developer, or viewer".to_string(),
        ));
    }

    let password = payload.password.clone();
    let hash = tokio::task::spawn_blocking(move || bcrypt::hash(password, 12))
        .await
        .map_err(|e| AppError::Internal(format!("Hash task failed: {}", e)))?
        .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))?;

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let allowed_ns = payload.allowed_namespaces.unwrap_or_default();
    let extra = sanitize_extra_permissions_csv(payload.extra_permissions.as_deref().unwrap_or(""));
    let custom_role_id = payload
        .custom_role_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if let Some(ref cid) = custom_role_id {
        let exists =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM custom_roles WHERE id = $1")
                .bind(cid)
                .fetch_one(&state.db)
                .await
                .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;
        if exists == 0 {
            return Err(AppError::ValidationError(
                "custom_role_id does not exist".to_string(),
            ));
        }
    }

    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, role, allowed_namespaces, extra_permissions, custom_role_id, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(&id)
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&hash)
    .bind(&role)
    .bind(&allowed_ns)
    .bind(&extra)
    .bind(&custom_role_id)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("UNIQUE") {
            AppError::Conflict(format!("User '{}' already exists", payload.username))
        } else {
            AppError::Internal(format!("Failed to create user: {}", e))
        }
    })?;

    let parsed_role = match role.as_str() {
        "admin" => Role::Admin,
        "developer" => Role::Developer,
        _ => Role::Viewer,
    };
    let allowed_vec: Vec<String> = if allowed_ns.is_empty() {
        vec![]
    } else {
        allowed_ns
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };
    state
        .auth_service
        .upsert_memory_user(
            &payload.username,
            &id,
            &hash,
            &payload.email,
            parsed_role,
            crate::middleware::permissions::parse_extra_permissions(&extra),
            allowed_vec,
            custom_role_id.clone(),
        )
        .await;

    Ok((
        StatusCode::CREATED,
        Json(UserInfo {
            id,
            username: payload.username,
            email: payload.email,
            role,
            allowed_namespaces: allowed_ns,
            extra_permissions: extra,
            custom_role_id,
            created_at: now,
        }),
    ))
}

/// Update a user (admin only)
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.email.is_none()
        && payload.role.is_none()
        && payload.allowed_namespaces.is_none()
        && payload.extra_permissions.is_none()
        && payload.custom_role_id.is_none()
    {
        return Err(AppError::ValidationError("No fields to update".to_string()));
    }

    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, role, allowed_namespaces, extra_permissions, custom_role_id, created_at FROM users WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

    let Some(existing) = row else {
        return Err(AppError::NotFound(format!("User '{}' not found", id)));
    };

    let now = chrono::Utc::now().to_rfc3339();

    if let Some(ref email) = payload.email {
        sqlx::query("UPDATE users SET email = $1, updated_at = $2 WHERE id = $3")
            .bind(email)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update email: {}", e)))?;
    }

    if let Some(ref role) = payload.role {
        let role = role.to_lowercase();
        if !["admin", "developer", "viewer"].contains(&role.as_str()) {
            return Err(AppError::ValidationError(
                "Role must be admin, developer, or viewer".to_string(),
            ));
        }
        sqlx::query("UPDATE users SET role = $1, updated_at = $2 WHERE id = $3")
            .bind(&role)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update role: {}", e)))?;
    }

    if let Some(ref ns) = payload.allowed_namespaces {
        sqlx::query("UPDATE users SET allowed_namespaces = $1, updated_at = $2 WHERE id = $3")
            .bind(ns)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update namespaces: {}", e)))?;
    }

    if let Some(ref extra) = payload.extra_permissions {
        let sanitized = sanitize_extra_permissions_csv(extra);
        sqlx::query("UPDATE users SET extra_permissions = $1, updated_at = $2 WHERE id = $3")
            .bind(&sanitized)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| {
                AppError::Internal(format!("Failed to update extra permissions: {}", e))
            })?;
    }

    if let Some(ref custom_role_id) = payload.custom_role_id {
        let cid = custom_role_id.trim();
        if cid.is_empty() {
            sqlx::query("UPDATE users SET custom_role_id = NULL, updated_at = $1 WHERE id = $2")
                .bind(&now)
                .bind(&id)
                .execute(&state.db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to clear custom role: {}", e)))?;
        } else {
            let exists =
                sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM custom_roles WHERE id = $1")
                    .bind(cid)
                    .fetch_one(&state.db)
                    .await
                    .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;
            if exists == 0 {
                return Err(AppError::ValidationError(
                    "custom_role_id does not exist".to_string(),
                ));
            }
            sqlx::query("UPDATE users SET custom_role_id = $1, updated_at = $2 WHERE id = $3")
                .bind(cid)
                .bind(&now)
                .bind(&id)
                .execute(&state.db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to update custom role: {}", e)))?;
        }
    }

    state
        .auth_service
        .reload_user_from_db(&existing.username)
        .await;

    Ok(Json(
        serde_json::json!({"status": "updated", "user_id": id}),
    ))
}

/// Delete a user (admin only)
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let row = sqlx::query_as::<_, (String,)>("SELECT username FROM users WHERE id = $1")
        .bind(&id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

    let Some((username,)) = row else {
        return Err(AppError::NotFound(format!("User '{}' not found", id)));
    };

    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete user: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("User '{}' not found", id)));
    }

    state.auth_service.remove_memory_user(&username).await;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: String,
    username: String,
    email: String,
    role: String,
    allowed_namespaces: String,
    extra_permissions: String,
    custom_role_id: Option<String>,
    created_at: String,
}
