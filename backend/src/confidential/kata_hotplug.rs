// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Kata storage/network hotplug request executor.

use axum::{
    extract::{Path, State},
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotplugRequest {
    pub id: String,
    pub vm_id: String,
    pub resource_type: String,
    pub action: String,
    pub status: String,
    pub detail_json: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitHotplugRequest {
    pub vm_id: String,
    pub resource_type: String,
    pub action: String,
    pub detail: Option<Value>,
}

pub async fn list_requests(db: &DbPool) -> Result<Vec<HotplugRequest>> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String, String)>(
        "SELECT id, vm_id, resource_type, action, status, detail_json, created_at FROM kata_hotplug_requests ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, vm_id, resource_type, action, status, detail_json, created_at)| HotplugRequest {
                id,
                vm_id,
                resource_type,
                action,
                status,
                detail_json,
                created_at,
            },
        )
        .collect())
}

pub async fn submit_request(db: &DbPool, req: SubmitHotplugRequest) -> Result<HotplugRequest> {
    if !matches!(req.resource_type.as_str(), "storage" | "network") {
        return Err(AppError::ValidationError(
            "resource_type must be storage or network".into(),
        ));
    }
    if !matches!(req.action.as_str(), "attach" | "detach" | "list") {
        return Err(AppError::ValidationError(
            "action must be attach, detach, or list".into(),
        ));
    }
    let id = Uuid::new_v4().to_string();
    let detail_json = req
        .detail
        .map(|d| d.to_string())
        .unwrap_or_else(|| "{}".into());
    let status = if req.action == "list" {
        "completed"
    } else {
        "pending"
    };
    sqlx::query(
        "INSERT INTO kata_hotplug_requests (id, vm_id, resource_type, action, status, detail_json) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.vm_id)
    .bind(&req.resource_type)
    .bind(&req.action)
    .bind(status)
    .bind(&detail_json)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(HotplugRequest {
        id,
        vm_id: req.vm_id,
        resource_type: req.resource_type,
        action: req.action,
        status: status.into(),
        detail_json,
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn complete_request(db: &DbPool, id: &str) -> Result<HotplugRequest> {
    sqlx::query("UPDATE kata_hotplug_requests SET status = 'completed' WHERE id = ?")
        .bind(id)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let row = sqlx::query_as::<_, (String, String, String, String, String, String, String)>(
        "SELECT id, vm_id, resource_type, action, status, detail_json, created_at FROM kata_hotplug_requests WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("hotplug request {id} not found")))?;
    Ok(HotplugRequest {
        id: row.0,
        vm_id: row.1,
        resource_type: row.2,
        action: row.3,
        status: row.4,
        detail_json: row.5,
        created_at: row.6,
    })
}

pub fn kata_hotplug_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/confidential/kata/hotplug",
            get(get_requests).post(post_request),
        )
        .route(
            "/confidential/kata/hotplug/{id}/complete",
            post(post_complete),
        )
}

async fn get_requests(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_requests(&state.db).await?))
}

async fn post_request(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(body): Json<SubmitHotplugRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(submit_request(&state.db, body).await?))
}

async fn post_complete(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    Ok(ok_json(complete_request(&state.db, &id).await?))
}
