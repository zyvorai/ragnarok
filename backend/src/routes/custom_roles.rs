// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::middleware::permissions::sanitize_extra_permissions_csv;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct CustomRoleInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub permissions: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCustomRoleRequest {
    pub name: String,
    pub description: Option<String>,
    pub permissions: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustomRoleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub permissions: Option<String>,
}

#[derive(sqlx::FromRow)]
struct CustomRoleRow {
    id: String,
    name: String,
    description: String,
    permissions: String,
    created_at: String,
    updated_at: String,
}

fn row_to_info(r: CustomRoleRow) -> CustomRoleInfo {
    CustomRoleInfo {
        id: r.id,
        name: r.name,
        description: r.description,
        permissions: r.permissions,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let n = name.trim();
    if n.is_empty() || n.len() > 64 {
        return Err(AppError::ValidationError(
            "Role name must be 1-64 characters".to_string(),
        ));
    }
    if !n
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ')
    {
        return Err(AppError::ValidationError(
            "Role name may only contain letters, numbers, spaces, hyphens, and underscores"
                .to_string(),
        ));
    }
    Ok(())
}

pub async fn list_custom_roles(
    State(state): State<AppState>,
) -> Result<Json<Vec<CustomRoleInfo>>, AppError> {
    let rows = sqlx::query_as::<_, CustomRoleRow>(
        "SELECT id, name, description, permissions, created_at, updated_at FROM custom_roles ORDER BY name",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list custom roles: {}", e)))?;

    Ok(Json(rows.into_iter().map(row_to_info).collect()))
}

pub async fn get_custom_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<CustomRoleInfo>, AppError> {
    let row = sqlx::query_as::<_, CustomRoleRow>(
        "SELECT id, name, description, permissions, created_at, updated_at FROM custom_roles WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

    match row {
        Some(r) => Ok(Json(row_to_info(r))),
        None => Err(AppError::NotFound(format!(
            "Custom role '{}' not found",
            id
        ))),
    }
}

pub async fn create_custom_role(
    State(state): State<AppState>,
    Json(payload): Json<CreateCustomRoleRequest>,
) -> Result<(StatusCode, Json<CustomRoleInfo>), AppError> {
    validate_name(&payload.name)?;
    let name = payload.name.trim().to_string();
    let description = payload.description.unwrap_or_default();
    let permissions = sanitize_extra_permissions_csv(payload.permissions.as_deref().unwrap_or(""));
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO custom_roles (id, name, description, permissions, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&description)
    .bind(&permissions)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("UNIQUE") {
            AppError::Conflict(format!("Custom role '{}' already exists", name))
        } else {
            AppError::Internal(format!("Failed to create custom role: {}", e))
        }
    })?;

    Ok((
        StatusCode::CREATED,
        Json(CustomRoleInfo {
            id,
            name,
            description,
            permissions,
            created_at: now.clone(),
            updated_at: now,
        }),
    ))
}

pub async fn update_custom_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateCustomRoleRequest>,
) -> Result<Json<CustomRoleInfo>, AppError> {
    if payload.name.is_none() && payload.description.is_none() && payload.permissions.is_none() {
        return Err(AppError::ValidationError("No fields to update".to_string()));
    }

    let existing = sqlx::query_as::<_, CustomRoleRow>(
        "SELECT id, name, description, permissions, created_at, updated_at FROM custom_roles WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

    if existing.is_none() {
        return Err(AppError::NotFound(format!(
            "Custom role '{}' not found",
            id
        )));
    }

    let now = chrono::Utc::now().to_rfc3339();

    if let Some(ref name) = payload.name {
        validate_name(name)?;
        sqlx::query("UPDATE custom_roles SET name = $1, updated_at = $2 WHERE id = $3")
            .bind(name.trim())
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update name: {}", e)))?;
    }

    if let Some(ref description) = payload.description {
        sqlx::query("UPDATE custom_roles SET description = $1, updated_at = $2 WHERE id = $3")
            .bind(description)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update description: {}", e)))?;
    }

    if let Some(ref permissions) = payload.permissions {
        let perms = sanitize_extra_permissions_csv(permissions);
        sqlx::query("UPDATE custom_roles SET permissions = $1, updated_at = $2 WHERE id = $3")
            .bind(&perms)
            .bind(&now)
            .bind(&id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update permissions: {}", e)))?;
        state.auth_service.reload_users_with_custom_role(&id).await;
    }

    get_custom_role(State(state), Path(id)).await
}

pub async fn delete_custom_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let result = sqlx::query("DELETE FROM custom_roles WHERE id = $1")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete custom role: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!(
            "Custom role '{}' not found",
            id
        )));
    }

    state.auth_service.reload_users_with_custom_role(&id).await;

    Ok(Json(json!({ "deleted": true, "id": id })))
}
