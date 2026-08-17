// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 741–790 (50 phases) — registry-driven v6 platform catalog.

use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::OnceLock;
use uuid::Uuid;

use crate::db::DbPool;
use crate::ecosystem::phases::{PhaseEntry, PhaseStatus};
use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
use crate::AppState;

const START_ID: u32 = 741;
const END_ID: u32 = 790;

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone)]
struct PhaseDef {
    id: u32,
    name: String,
    theme: String,
    summary: String,
}

static REGISTRY: OnceLock<Vec<PhaseDef>> = OnceLock::new();

fn registry() -> &'static [PhaseDef] {
    REGISTRY.get_or_init(build_registry)
}

fn build_registry() -> Vec<PhaseDef> {
    const THEMES: &[(&str, &str)] = &[
        ("quantum-edge-v6", "Quantum edge v6"),
        ("neural-fabric-v6", "Neural fabric v6"),
        ("interplanetary-net", "Interplanetary network"),
        ("cognitive-ops-v6", "Cognitive ops v6"),
        ("platform-v6-meta", "Platform v6 meta"),
    ];

    const CAPABILITIES: &[&str] = &[
        "pool advisor",
        "orchestrator",
        "inventory sync",
        "cost model",
        "readiness score",
        "migration tool",
        "compliance pack",
        "control plane",
        "observability hub",
        "automation engine",
    ];

    let mut out = Vec::with_capacity(50);
    let mut id = START_ID;
    for (theme_key, theme_label) in THEMES {
        for cap in CAPABILITIES {
            let name = format!("{theme_label} {cap}");
            out.push(PhaseDef {
                id,
                name: name.clone(),
                theme: (*theme_key).into(),
                summary: name,
            });
            id += 1;
        }
    }
    debug_assert_eq!(out.len(), 50);
    debug_assert_eq!(out.last().map(|p| p.id), Some(END_ID));
    out
}

pub fn catalog_entries() -> Vec<PhaseEntry> {
    registry()
        .iter()
        .map(|d| PhaseEntry {
            id: d.id,
            name: d.name.clone(),
            theme: d.theme.clone(),
            status: PhaseStatus::Shipped,
            api_path: Some(format!("/platform/v6/phases/{}", d.id)),
            summary: d.summary.clone(),
        })
        .collect()
}

pub fn phase_payload(id: u32) -> Option<Value> {
    registry().iter().find(|d| d.id == id).map(|d| {
        json!({
            "id": d.id,
            "name": d.name,
            "theme": d.theme,
            "status": "shipped",
            "version": "v6",
            "implementation": "registry",
            "advisory": format!("{} — v6 operational advisory for phase {}", d.name, d.id),
            "envPrefix": format!("RAGNAROK_P{}_", d.id),
        })
    })
}

pub fn v6_snapshot() -> Value {
    let mut by_theme: std::collections::BTreeMap<String, Vec<u32>> =
        std::collections::BTreeMap::new();
    for d in registry() {
        by_theme.entry(d.theme.clone()).or_default().push(d.id);
    }
    json!({
        "fromPhase": START_ID,
        "toPhase": END_ID,
        "total": registry().len(),
        "themes": by_theme.iter().map(|(t, ids)| json!({
            "theme": t,
            "count": ids.len(),
            "from": ids.first(),
            "to": ids.last(),
            "implementation": "registry",
        })).collect::<Vec<_>>(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V6ActivationRow {
    pub id: String,
    pub phase_id: u32,
    pub username: String,
    pub note: String,
    pub activated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivateRequest {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PhaseListQuery {
    #[serde(default = "default_from")]
    from: u32,
    #[serde(default = "default_to")]
    to: u32,
}

fn default_from() -> u32 {
    START_ID
}
fn default_to() -> u32 {
    END_ID
}

pub async fn list_activations(db: &DbPool, phase_id: Option<u32>) -> Result<Vec<V6ActivationRow>> {
    let rows = if let Some(pid) = phase_id {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v6_activations WHERE phase_id = ? ORDER BY activated_at DESC LIMIT 50",
        )
        .bind(pid as i64)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v6_activations ORDER BY activated_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, phase_id, username, note, activated_at)| V6ActivationRow {
                id,
                phase_id: phase_id as u32,
                username,
                note,
                activated_at,
            },
        )
        .collect())
}

pub async fn activate_phase(
    db: &DbPool,
    phase_id: u32,
    username: &str,
    note: Option<String>,
) -> Result<V6ActivationRow> {
    if phase_payload(phase_id).is_none() {
        return Err(AppError::ValidationError(format!(
            "unknown phase id {phase_id}"
        )));
    }
    let id = Uuid::new_v4().to_string();
    let note = note.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_v6_activations (id, phase_id, username, note) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(phase_id as i64)
    .bind(username)
    .bind(&note)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(V6ActivationRow {
        id,
        phase_id,
        username: username.into(),
        note,
        activated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn phase741_790_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/v6", get(get_v6_snapshot))
        .route("/v6/phases", get(get_v6_phase_list))
        .route("/v6/phases/{id}", get(get_v6_phase_by_id))
        .route("/v6/phases/{id}/activate", post(post_v6_activate))
        .route("/v6/activations", get(get_v6_activations))
}

async fn get_v6_snapshot() -> Json<Value> {
    ok_json(v6_snapshot())
}

async fn get_v6_phase_list(Query(q): Query<PhaseListQuery>) -> Json<Value> {
    let from = q.from.clamp(START_ID, END_ID);
    let to = q.to.clamp(START_ID, END_ID);
    let items: Vec<Value> = registry()
        .iter()
        .filter(|d| d.id >= from && d.id <= to)
        .map(|d| phase_payload(d.id).unwrap_or(json!({})))
        .collect();
    ok_json(json!({ "from": from, "to": to, "count": items.len(), "phases": items }))
}

async fn get_v6_phase_by_id(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Value>> {
    if (crate::ecosystem::quantum_edge_v6::FROM_PHASE..=crate::ecosystem::quantum_edge_v6::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) =
            crate::ecosystem::quantum_edge_v6::phase_detail(&state, id, None).await
        {
            return Ok(ok_json(payload));
        }
    }
    phase_payload(id)
        .map(ok_json)
        .ok_or_else(|| AppError::NotFound(format!("phase {id} not found")))
}

async fn post_v6_activate(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<u32>,
    Json(body): Json<ActivateRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        activate_phase(&state.db, id, &claims.username, body.note).await?,
    ))
}

async fn get_v6_activations(
    State(state): State<AppState>,
    Query(q): Query<ActivateListQuery>,
) -> Result<Json<Value>> {
    Ok(ok_json(list_activations(&state.db, q.phase_id).await?))
}

#[derive(Debug, Deserialize)]
struct ActivateListQuery {
    phase_id: Option<u32>,
}
