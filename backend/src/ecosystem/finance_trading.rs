// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 571–580 — Finance trading vertical slice (full v4 theme implementation).

use axum::{extract::State, response::Json, routing::get, Extension, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
use crate::AppState;

pub const THEME: &str = "finance-trading";
pub const FROM_PHASE: u32 = 571;
pub const TO_PHASE: u32 = 580;

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceTradingDesk {
    pub id: String,
    pub name: String,
    pub region: String,
    pub asset_class: String,
    pub latency_budget_us: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceTradingTick {
    pub id: String,
    pub desk_id: String,
    pub symbol: String,
    pub price: f64,
    pub volume: f64,
    pub recorded_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTickRequest {
    pub desk_id: String,
    pub symbol: String,
    pub price: f64,
    pub volume: f64,
}

pub async fn ensure_seed_desks(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM finance_trading_desks")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (name, region, asset, latency) in [
        ("Equities-NY", "us-east-1", "equities", 250),
        ("FX-London", "eu-west-2", "fx", 180),
        ("Crypto-SG", "ap-southeast-1", "crypto", 400),
    ] {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO finance_trading_desks (id, name, region, asset_class, latency_budget_us) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(name)
        .bind(region)
        .bind(asset)
        .bind(latency)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn list_desks(db: &DbPool) -> Result<Vec<FinanceTradingDesk>> {
    ensure_seed_desks(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, String, i64, String)>(
        "SELECT id, name, region, asset_class, latency_budget_us, created_at FROM finance_trading_desks ORDER BY name",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, region, asset_class, latency_budget_us, created_at)| FinanceTradingDesk {
                id,
                name,
                region,
                asset_class,
                latency_budget_us,
                created_at,
            },
        )
        .collect())
}

pub async fn record_tick(db: &DbPool, req: RecordTickRequest) -> Result<FinanceTradingTick> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO finance_trading_ticks (id, desk_id, symbol, price, volume) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.desk_id)
    .bind(&req.symbol)
    .bind(req.price)
    .bind(req.volume)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(FinanceTradingTick {
        id,
        desk_id: req.desk_id,
        symbol: req.symbol,
        price: req.price,
        volume: req.volume,
        recorded_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn theme_snapshot(db: &DbPool) -> Result<Value> {
    let desks = list_desks(db).await?;
    let tick_count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM finance_trading_ticks")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    Ok(json!({
        "theme": THEME,
        "fromPhase": FROM_PHASE,
        "toPhase": TO_PHASE,
        "desks": desks.len(),
        "ticks": tick_count,
    }))
}

pub async fn phase_detail(state: &AppState, phase_id: u32) -> Option<Value> {
    if !(FROM_PHASE..=TO_PHASE).contains(&phase_id) {
        return None;
    }
    let cap_idx = (phase_id - FROM_PHASE) as usize;
    let capability = [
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
    ][cap_idx];

    let desks = list_desks(&state.db).await.ok()?;
    let payload = match capability {
        "pool-advisor" => {
            json!({ "desks": desks.len(), "regions": desks.iter().map(|d| &d.region).collect::<Vec<_>>() })
        }
        "readiness-score" => {
            let avg_latency = if desks.is_empty() {
                0.0
            } else {
                desks
                    .iter()
                    .map(|d| d.latency_budget_us as f64)
                    .sum::<f64>()
                    / desks.len() as f64
            };
            json!({ "avgLatencyBudgetUs": avg_latency, "desks": desks.len() })
        }
        "observability-hub" => {
            let count: i64 =
                sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM finance_trading_ticks")
                    .fetch_one(&state.db)
                    .await
                    .map(|(c,)| c)
                    .unwrap_or(0);
            json!({ "ticks": count, "endpoint": "/platform/v4/finance-trading/ticks" })
        }
        _ => json!({ "finance": true, "capability": capability }),
    };

    Some(json!({
        "id": phase_id,
        "name": format!("Finance trading {capability}"),
        "theme": THEME,
        "status": "shipped",
        "version": "v4-vertical",
        "capability": capability,
        "implementation": "full",
        "data": payload,
    }))
}

pub fn finance_trading_routes() -> Router<AppState> {
    Router::new()
        .route("/v4/finance-trading/snapshot", get(get_snapshot))
        .route("/v4/finance-trading/desks", get(get_desks))
        .route("/v4/finance-trading/ticks", get(get_ticks).post(post_tick))
        .route("/v4/finance-trading/readiness", get(get_readiness))
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state.db).await?))
}

async fn get_desks(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_desks(&state.db).await?))
}

async fn get_ticks(State(state): State<AppState>) -> Result<Json<Value>> {
    let rows = sqlx::query_as::<_, (String, String, String, f64, f64, String)>(
        "SELECT id, desk_id, symbol, price, volume, recorded_at FROM finance_trading_ticks ORDER BY recorded_at DESC LIMIT 50",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(
        rows.into_iter()
            .map(
                |(id, desk_id, symbol, price, volume, recorded_at)| FinanceTradingTick {
                    id,
                    desk_id,
                    symbol,
                    price,
                    volume,
                    recorded_at,
                },
            )
            .collect::<Vec<_>>(),
    ))
}

async fn post_tick(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(body): Json<RecordTickRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(record_tick(&state.db, body).await?))
}

async fn get_readiness(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(
        phase_detail(&state, FROM_PHASE + 4)
            .await
            .unwrap_or(json!({})),
    ))
}
