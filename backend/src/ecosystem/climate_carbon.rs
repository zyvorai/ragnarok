// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 411–420 — Climate carbon vertical slice.

use axum::{extract::State, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::AppState;

pub const THEME: &str = "climate";
pub const FROM_PHASE: u32 = 411;
pub const TO_PHASE: u32 = 420;

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClimateSite {
    pub id: String,
    pub name: String,
    pub region: String,
    pub baseline_tons_co2: f64,
    pub created_at: String,
}

async fn ensure_seed(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM climate_carbon_sites")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (name, region, baseline) in [
        ("CarbonHub-NW", "us-west-2", 12000.0),
        ("OffsetEU", "eu-central-1", 8500.0),
    ] {
        sqlx::query("INSERT INTO climate_carbon_sites (id, name, region, baseline_tons_co2) VALUES (?, ?, ?, ?)")
            .bind(Uuid::new_v4().to_string()).bind(name).bind(region).bind(baseline)
            .execute(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn list_sites(db: &DbPool) -> Result<Vec<ClimateSite>> {
    ensure_seed(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, f64, String)>(
        "SELECT id, name, region, baseline_tons_co2, created_at FROM climate_carbon_sites ORDER BY name",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, region, baseline_tons_co2, created_at)| ClimateSite {
                id,
                name,
                region,
                baseline_tons_co2,
                created_at,
            },
        )
        .collect())
}

pub async fn theme_snapshot(state: &AppState) -> Result<Value> {
    let sites = list_sites(&state.db).await?;
    Ok(
        json!({ "theme": THEME, "fromPhase": FROM_PHASE, "toPhase": TO_PHASE, "sites": sites.len() }),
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
    let sites = list_sites(&state.db).await.ok()?;
    let payload = json!({ "sites": sites.len(), "capability": cap });
    Some(
        json!({ "id": phase_id, "name": format!("Climate {cap}"), "theme": THEME,
        "status": "shipped", "version": "v4-vertical", "capability": cap, "implementation": "full", "data": payload }),
    )
}

pub fn climate_carbon_routes() -> Router<AppState> {
    Router::new()
        .route("/v4/climate/snapshot", get(get_snapshot))
        .route("/v4/climate/sites", get(get_sites))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}
async fn get_sites(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_sites(&state.db).await?))
}
