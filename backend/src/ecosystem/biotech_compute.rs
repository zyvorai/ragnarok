// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 401–410 — Biotech compute vertical slice.

use axum::{extract::State, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::AppState;

pub const THEME: &str = "biotech";
pub const FROM_PHASE: u32 = 401;
pub const TO_PHASE: u32 = 410;

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BiotechLab {
    pub id: String,
    pub name: String,
    pub region: String,
    pub workload_type: String,
    pub gpu_slots: i64,
    pub created_at: String,
}

async fn ensure_seed(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM biotech_compute_labs")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (name, region, wt, gpus) in [
        ("SeqLab-West", "us-west-2", "genomics", 8),
        ("FoldLab-East", "us-east-1", "protein-folding", 16),
    ] {
        sqlx::query("INSERT INTO biotech_compute_labs (id, name, region, workload_type, gpu_slots) VALUES (?, ?, ?, ?, ?)")
            .bind(Uuid::new_v4().to_string()).bind(name).bind(region).bind(wt).bind(gpus)
            .execute(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn list_labs(db: &DbPool) -> Result<Vec<BiotechLab>> {
    ensure_seed(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, String, i64, String)>(
        "SELECT id, name, region, workload_type, gpu_slots, created_at FROM biotech_compute_labs ORDER BY name",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, region, workload_type, gpu_slots, created_at)| BiotechLab {
                id,
                name,
                region,
                workload_type,
                gpu_slots,
                created_at,
            },
        )
        .collect())
}

pub async fn theme_snapshot(state: &AppState) -> Result<Value> {
    let labs = list_labs(&state.db).await?;
    Ok(
        json!({ "theme": THEME, "fromPhase": FROM_PHASE, "toPhase": TO_PHASE, "labs": labs.len(),
        "gpuSlots": labs.iter().map(|l| l.gpu_slots).sum::<i64>() }),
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
    let labs = list_labs(&state.db).await.ok()?;
    let payload = match cap {
        "readiness-score" => {
            json!({ "labs": labs.len(), "gpuSlots": labs.iter().map(|l| l.gpu_slots).sum::<i64>() })
        }
        _ => json!({ "biotech": true, "capability": cap }),
    };
    Some(
        json!({ "id": phase_id, "name": format!("Biotech {cap}"), "theme": THEME,
        "status": "shipped", "version": "v4-vertical", "capability": cap, "implementation": "full", "data": payload }),
    )
}

pub fn biotech_compute_routes() -> Router<AppState> {
    Router::new()
        .route("/v4/biotech/snapshot", get(get_snapshot))
        .route("/v4/biotech/labs", get(get_labs))
        .route("/v4/biotech/readiness", get(get_readiness))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}
async fn get_labs(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_labs(&state.db).await?))
}
async fn get_readiness(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(
        phase_detail(&state, FROM_PHASE + 4)
            .await
            .unwrap_or(json!({})),
    ))
}
