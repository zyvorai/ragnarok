// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phase 173 — Swarm robotics fleet executor (live edge enrollment events).

use axum::{
    extract::State,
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
pub struct FleetEvent {
    pub id: String,
    pub fleet_id: String,
    pub robot_id: String,
    pub event_type: String,
    pub detail_json: String,
    pub recorded_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollRobotRequest {
    pub fleet_id: String,
    pub robot_id: String,
    pub event_type: Option<String>,
    pub detail: Option<Value>,
}

pub async fn list_events(db: &DbPool, fleet_id: Option<&str>) -> Result<Vec<FleetEvent>> {
    let rows = if let Some(fid) = fleet_id {
        sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT id, fleet_id, robot_id, event_type, detail_json, recorded_at FROM swarm_robotics_fleet_events WHERE fleet_id = ? ORDER BY recorded_at DESC LIMIT 100",
        )
        .bind(fid)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT id, fleet_id, robot_id, event_type, detail_json, recorded_at FROM swarm_robotics_fleet_events ORDER BY recorded_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, fleet_id, robot_id, event_type, detail_json, recorded_at)| FleetEvent {
                id,
                fleet_id,
                robot_id,
                event_type,
                detail_json,
                recorded_at,
            },
        )
        .collect())
}

pub async fn enroll_robot(db: &DbPool, req: EnrollRobotRequest) -> Result<FleetEvent> {
    let id = Uuid::new_v4().to_string();
    let event_type = req.event_type.unwrap_or_else(|| "enrolled".into());
    let detail_json = req
        .detail
        .map(|d| d.to_string())
        .unwrap_or_else(|| "{}".into());
    sqlx::query(
        "INSERT INTO swarm_robotics_fleet_events (id, fleet_id, robot_id, event_type, detail_json) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.fleet_id)
    .bind(&req.robot_id)
    .bind(&event_type)
    .bind(&detail_json)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(FleetEvent {
        id,
        fleet_id: req.fleet_id,
        robot_id: req.robot_id,
        event_type,
        detail_json,
        recorded_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn fleet_status(db: &DbPool) -> Result<Value> {
    let events = list_events(db, None).await?;
    let fleets: std::collections::HashSet<_> = events.iter().map(|e| e.fleet_id.clone()).collect();
    Ok(json!({
        "phase": 173,
        "fleets": fleets.len(),
        "robots": events.iter().map(|e| &e.robot_id).collect::<std::collections::HashSet<_>>().len(),
        "events": events.len(),
        "live": true,
    }))
}

pub fn swarm_robotics_routes() -> Router<AppState> {
    Router::new()
        .route("/edge/swarm-robotics", get(get_status).post(post_enroll))
        .route("/edge/swarm-robotics/events", get(get_events))
}

async fn get_status(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(fleet_status(&state.db).await?))
}

async fn get_events(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_events(&state.db, None).await?))
}

async fn post_enroll(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(body): Json<EnrollRobotRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(enroll_robot(&state.db, body).await?))
}
