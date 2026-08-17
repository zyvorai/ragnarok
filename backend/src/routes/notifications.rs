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
pub struct NotificationChannel {
    pub id: String,
    pub name: String,
    pub channel_type: String,
    pub config: serde_json::Value,
    pub events: Vec<String>,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    pub channel_type: String,
    pub config: serde_json::Value,
    pub events: Option<Vec<String>>,
}

/// List all notification channels
pub async fn list_channels(
    State(state): State<AppState>,
) -> Result<Json<Vec<NotificationChannel>>, AppError> {
    let rows = sqlx::query_as::<_, ChannelRow>(
        "SELECT id, name, channel_type, config, events, enabled, created_at FROM notification_channels ORDER BY name"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list channels: {}", e)))?;

    Ok(Json(rows.into_iter().map(|r| r.into()).collect()))
}

/// Create a notification channel
pub async fn create_channel(
    State(state): State<AppState>,
    Json(payload): Json<CreateChannelRequest>,
) -> Result<(StatusCode, Json<NotificationChannel>), AppError> {
    if !["webhook", "slack", "email", "pagerduty"].contains(&payload.channel_type.as_str()) {
        return Err(AppError::ValidationError(
            "channel_type must be webhook, slack, email, or pagerduty".to_string(),
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let events = payload.events.unwrap_or_else(|| {
        vec![
            "incident".to_string(),
            "migration_failed".to_string(),
            "security".to_string(),
        ]
    });
    let config_str = serde_json::to_string(&payload.config).unwrap_or_else(|_| "{}".to_string());
    let events_str = serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string());

    sqlx::query(
        "INSERT INTO notification_channels (id, name, channel_type, config, events, enabled, created_at)
         VALUES (?, ?, ?, ?, ?, 1, ?)"
    )
    .bind(&id)
    .bind(&payload.name)
    .bind(&payload.channel_type)
    .bind(&config_str)
    .bind(&events_str)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to create channel: {}", e)))?;

    Ok((
        StatusCode::CREATED,
        Json(NotificationChannel {
            id,
            name: payload.name,
            channel_type: payload.channel_type,
            config: payload.config,
            events,
            enabled: true,
            created_at: now,
        }),
    ))
}

/// Send a test payload to a notification channel.
pub async fn test_channel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    crate::services::notification_service::NotificationService::send_test(&state.db, &id).await?;
    Ok(Json(
        serde_json::json!({ "status": "sent", "channel_id": id }),
    ))
}

/// Delete a notification channel
pub async fn delete_channel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM notification_channels WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete channel: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Channel '{}' not found", id)));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(sqlx::FromRow)]
struct ChannelRow {
    id: String,
    name: String,
    channel_type: String,
    config: String,
    events: String,
    enabled: i32,
    created_at: String,
}

impl From<ChannelRow> for NotificationChannel {
    fn from(r: ChannelRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            channel_type: r.channel_type,
            config: serde_json::from_str(&r.config).unwrap_or(serde_json::json!({})),
            events: serde_json::from_str(&r.events).unwrap_or_default(),
            enabled: r.enabled != 0,
            created_at: r.created_at,
        }
    }
}
