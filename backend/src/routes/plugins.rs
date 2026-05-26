// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};

use crate::error::AppError;
use crate::routes::{PaginatedResponse, PaginationParams};
use crate::services::plugin_service::{Plugin, PluginRegistration};
use crate::AppState;

/// List all registered plugins with pagination
pub async fn list_plugins(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Plugin>>, AppError> {
    let list = state.plugin_service.list_plugins().await;
    Ok(Json(PaginatedResponse::from_vec(
        list.plugins,
        &pagination,
    )))
}

/// Get a single plugin by ID
pub async fn get_plugin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Plugin>, AppError> {
    if id.is_empty() || id.len() > 253 {
        return Err(AppError::ValidationError("Invalid plugin ID".to_string()));
    }
    let plugin = state.plugin_service.get_plugin(&id).await?;
    Ok(Json(plugin))
}

/// Register a new plugin
pub async fn register_plugin(
    State(state): State<AppState>,
    Json(payload): Json<PluginRegistration>,
) -> Result<(StatusCode, Json<Plugin>), AppError> {
    let plugin = state.plugin_service.register_plugin(payload).await?;
    Ok((StatusCode::CREATED, Json(plugin)))
}

/// Unregister (remove) a plugin
pub async fn unregister_plugin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    if id.is_empty() || id.len() > 253 {
        return Err(AppError::ValidationError("Invalid plugin ID".to_string()));
    }
    state.plugin_service.unregister_plugin(&id).await?;
    Ok(Json(
        serde_json::json!({"status": "unregistered", "plugin": id}),
    ))
}

#[derive(Debug, serde::Deserialize)]
pub struct ToggleRequest {
    pub enabled: bool,
}

/// Enable or disable a plugin
pub async fn toggle_plugin(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ToggleRequest>,
) -> Result<Json<Plugin>, AppError> {
    if id.is_empty() || id.len() > 253 {
        return Err(AppError::ValidationError("Invalid plugin ID".to_string()));
    }
    let plugin = state
        .plugin_service
        .toggle_plugin(&id, payload.enabled)
        .await?;
    Ok(Json(plugin))
}
