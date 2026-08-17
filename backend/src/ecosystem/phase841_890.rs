// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 841–890 (50 phases) — registry-driven v8 platform catalog.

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
use crate::middleware::cluster::ClusterContext;
use crate::routes::cluster_opt;
use crate::services::auth_service::Claims;
use crate::AppState;

const START_ID: u32 = 841;
const END_ID: u32 = 890;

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
        ("edge-ai-v8", "Edge AI v8"),
        ("quantum-cloud-v8", "Quantum cloud v8"),
        ("digital-twin-v8", "Digital twin v8"),
        ("sovereign-ai-v8", "Sovereign AI v8"),
        ("platform-v8-meta", "Platform v8 meta"),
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
            api_path: if d.theme == "edge-ai-v8" {
                Some("/platform/v8/edge-ai/snapshot".into())
            } else {
                Some(format!("/platform/v8/phases/{}", d.id))
            },
            summary: d.summary.clone(),
        })
        .collect()
}

pub fn phase_payload(id: u32) -> Option<Value> {
    registry().iter().find(|d| d.id == id).map(|d| {
        let implementation = if d.theme == "edge-ai-v8" {
            "full"
        } else {
            "registry"
        };
        let api_prefix = if d.theme == "edge-ai-v8" {
            "/platform/v8/edge-ai"
        } else {
            "/platform/v8/phases"
        };
        json!({
            "id": d.id,
            "name": d.name,
            "theme": d.theme,
            "status": "shipped",
            "version": "v8",
            "implementation": implementation,
            "apiPrefix": api_prefix,
            "advisory": format!("{} — v8 operational advisory for phase {}", d.name, d.id),
            "envPrefix": format!("RAGNAROK_P{}_", d.id),
        })
    })
}

pub fn v8_snapshot() -> Value {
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
            "implementation": if t == "edge-ai-v8" { "full" } else { "registry" },
        })).collect::<Vec<_>>(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V8ActivationRow {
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

pub async fn list_activations(db: &DbPool, phase_id: Option<u32>) -> Result<Vec<V8ActivationRow>> {
    let rows = if let Some(pid) = phase_id {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v8_activations WHERE phase_id = ? ORDER BY activated_at DESC LIMIT 50",
        )
        .bind(pid as i64)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v8_activations ORDER BY activated_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, phase_id, username, note, activated_at)| V8ActivationRow {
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
) -> Result<V8ActivationRow> {
    if phase_payload(phase_id).is_none() {
        return Err(AppError::ValidationError(format!(
            "unknown phase id {phase_id}"
        )));
    }
    let id = Uuid::new_v4().to_string();
    let note = note.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_v8_activations (id, phase_id, username, note) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(phase_id as i64)
    .bind(username)
    .bind(&note)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(V8ActivationRow {
        id,
        phase_id,
        username: username.into(),
        note,
        activated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn phase841_890_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/v8", get(get_v8_snapshot))
        .route("/v8/phases", get(get_v8_phase_list))
        .route("/v8/phases/{id}", get(get_v8_phase_by_id))
        .route("/v8/phases/{id}/activate", post(post_v8_activate))
        .route("/v8/activations", get(get_v8_activations))
}

async fn get_v8_snapshot() -> Json<Value> {
    ok_json(v8_snapshot())
}

async fn get_v8_phase_list(Query(q): Query<PhaseListQuery>) -> Json<Value> {
    let from = q.from.clamp(START_ID, END_ID);
    let to = q.to.clamp(START_ID, END_ID);
    let items: Vec<Value> = registry()
        .iter()
        .filter(|d| d.id >= from && d.id <= to)
        .map(|d| phase_payload(d.id).unwrap_or(json!({})))
        .collect();
    ok_json(json!({ "from": from, "to": to, "count": items.len(), "phases": items }))
}

async fn get_v8_phase_by_id(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<u32>,
) -> Result<Json<Value>> {
    if (crate::ecosystem::edge_ai_v8::FROM_PHASE..=crate::ecosystem::edge_ai_v8::TO_PHASE)
        .contains(&id)
    {
        let client = state
            .cluster_manager
            .get_client(cluster_opt(&cluster))
            .await
            .ok();
        if let Some(payload) = crate::ecosystem::edge_ai_v8::phase_detail(&state, id, client).await
        {
            return Ok(ok_json(payload));
        }
    }
    phase_payload(id)
        .map(ok_json)
        .ok_or_else(|| AppError::NotFound(format!("phase {id} not found")))
}

async fn post_v8_activate(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<u32>,
    Json(body): Json<ActivateRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        activate_phase(&state.db, id, &claims.username, body.note).await?,
    ))
}

async fn get_v8_activations(
    State(state): State<AppState>,
    Query(q): Query<ActivateListQuery>,
) -> Result<Json<Value>> {
    Ok(ok_json(list_activations(&state.db, q.phase_id).await?))
}

#[derive(Debug, Deserialize)]
struct ActivateListQuery {
    phase_id: Option<u32>,
}
