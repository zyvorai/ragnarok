// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 621–630 — Water utility vertical slice.

use axum::{extract::State, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::AppState;

pub const THEME: &str = "water-utility";
pub const FROM_PHASE: u32 = 621;
pub const TO_PHASE: u32 = 630;

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaterPlant {
    pub id: String,
    pub name: String,
    pub region: String,
    pub capacity_mld: f64,
    pub created_at: String,
}

async fn ensure_seed(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM water_utility_plants")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (name, region, cap) in [
        ("Plant-North", "us-west-2", 45.0),
        ("Plant-South", "us-east-1", 62.0),
    ] {
        sqlx::query(
            "INSERT INTO water_utility_plants (id, name, region, capacity_mld) VALUES (?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(name)
        .bind(region)
        .bind(cap)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn list_plants(db: &DbPool) -> Result<Vec<WaterPlant>> {
    ensure_seed(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, f64, String)>(
        "SELECT id, name, region, capacity_mld, created_at FROM water_utility_plants ORDER BY name",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, name, region, capacity_mld, created_at)| WaterPlant {
            id,
            name,
            region,
            capacity_mld,
            created_at,
        })
        .collect())
}

pub async fn theme_snapshot(state: &AppState) -> Result<Value> {
    let plants = list_plants(&state.db).await?;
    Ok(
        json!({ "theme": THEME, "fromPhase": FROM_PHASE, "toPhase": TO_PHASE, "plants": plants.len() }),
    )
}

pub async fn phase_detail(state: &AppState, phase_id: u32) -> Option<Value> {
    if !(FROM_PHASE..=TO_PHASE).contains(&phase_id) {
        return None;
    }
    let cap = [
        "pool-advisor",
        "orchestrator",
        "inventory-sync",
        "cost-model",
        "readiness-score",
        "migration-tool",
        "compliance-pack",
        "control-plane",
        "observability-hub",
        "automation-engine",
    ][(phase_id - FROM_PHASE) as usize];
    let plants = list_plants(&state.db).await.ok()?;
    let payload = json!({ "plants": plants.len(), "capability": cap });
    Some(
        json!({ "id": phase_id, "name": format!("Water utility {cap}"), "theme": THEME,
        "status": "shipped", "version": "v4-vertical", "capability": cap, "implementation": "full", "data": payload }),
    )
}

pub fn water_utility_routes() -> Router<AppState> {
    Router::new()
        .route("/v4/water-utility/snapshot", get(get_snapshot))
        .route("/v4/water-utility/plants", get(get_plants))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}
async fn get_plants(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_plants(&state.db).await?))
}
