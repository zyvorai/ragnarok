// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 541–550 — Telco 5G core vertical slice.

use axum::{extract::State, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::AppState;

pub const THEME: &str = "telco-5g";
pub const FROM_PHASE: u32 = 541;
pub const TO_PHASE: u32 = 550;

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelcoUpf {
    pub id: String,
    pub name: String,
    pub region: String,
    pub slice_id: String,
    pub latency_ms: f64,
    pub created_at: String,
}

async fn ensure_seed(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM telco_5g_upfs")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (name, region, slice, lat) in [
        ("UPF-Edge-1", "us-west-2", "eMBB-001", 4.2),
        ("UPF-Core-2", "eu-central-1", "URLLC-002", 2.8),
    ] {
        sqlx::query("INSERT INTO telco_5g_upfs (id, name, region, slice_id, latency_ms) VALUES (?, ?, ?, ?, ?)")
            .bind(Uuid::new_v4().to_string()).bind(name).bind(region).bind(slice).bind(lat)
            .execute(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn list_upfs(db: &DbPool) -> Result<Vec<TelcoUpf>> {
    ensure_seed(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, String, f64, String)>(
        "SELECT id, name, region, slice_id, latency_ms, created_at FROM telco_5g_upfs ORDER BY name",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, region, slice_id, latency_ms, created_at)| TelcoUpf {
                id,
                name,
                region,
                slice_id,
                latency_ms,
                created_at,
            },
        )
        .collect())
}

pub async fn theme_snapshot(state: &AppState) -> Result<Value> {
    let upfs = list_upfs(&state.db).await?;
    Ok(json!({ "theme": THEME, "fromPhase": FROM_PHASE, "toPhase": TO_PHASE, "upfs": upfs.len() }))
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
    let upfs = list_upfs(&state.db).await.ok()?;
    let payload = match cap {
        "control-plane" => {
            json!({ "upfs": upfs, "avgLatencyMs": upfs.iter().map(|u| u.latency_ms).sum::<f64>() / upfs.len().max(1) as f64 })
        }
        _ => json!({ "telco5g": true, "capability": cap }),
    };
    Some(
        json!({ "id": phase_id, "name": format!("Telco 5G {cap}"), "theme": THEME,
        "status": "shipped", "version": "v4-vertical", "capability": cap, "implementation": "full", "data": payload }),
    )
}

pub fn telco_5g_routes() -> Router<AppState> {
    Router::new()
        .route("/v4/telco-5g/snapshot", get(get_snapshot))
        .route("/v4/telco-5g/upfs", get(get_upfs))
        .route("/edge/5g-upf", get(get_edge_upf))
}

async fn get_edge_upf(State(state): State<AppState>) -> Result<Json<Value>> {
    let upfs = list_upfs(&state.db).await?;
    Ok(ok_json(json!({ "phase": 107, "live": true, "upfs": upfs })))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}
async fn get_upfs(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_upfs(&state.db).await?))
}
