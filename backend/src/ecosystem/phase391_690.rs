// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 391–690 (300 phases) — registry-driven v4 platform catalog.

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
use crate::services::auth_service::Claims;
use crate::AppState;

const START_ID: u32 = 391;
const END_ID: u32 = 690;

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
        ("space-edge", "Space edge"),
        ("biotech", "Biotech compute"),
        ("climate", "Climate carbon"),
        ("autonomous", "Autonomous vehicles"),
        ("smart-city", "Smart cities"),
        ("metaverse", "Metaverse XR"),
        ("web3", "Blockchain Web3"),
        ("neuro-symbolic", "Neuro-symbolic AI"),
        ("neuromorphic", "Neuromorphic compute"),
        ("photonic", "Photonic computing"),
        ("dna-storage", "DNA storage"),
        ("trusted-research", "Trusted research"),
        ("academic-hpc", "Academic HPC"),
        ("media-stream", "Media streaming"),
        ("gaming-cloud", "Gaming cloud"),
        ("telco-5g", "Telco 5G core"),
        ("retail-edge", "Retail edge"),
        ("health-imaging", "Healthcare imaging"),
        ("finance-trading", "Finance trading"),
        ("insurtech", "Insurtech risk"),
        ("legal-tech", "Legal tech"),
        ("agtech", "Agtech precision"),
        ("energy-grid", "Energy grid"),
        ("water-utility", "Water utility"),
        ("mining-remote", "Mining remote ops"),
        ("defense-tactical", "Defense tactical"),
        ("civic-gov", "Civic govcloud"),
        ("nonprofit", "Nonprofit impact"),
        ("open-foundation", "Open source foundation"),
        ("platform-v5", "Platform v5 preview"),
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

    let mut out = Vec::with_capacity(300);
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
    debug_assert_eq!(out.len(), 300);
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
            api_path: Some(format!("/platform/v4/phases/{}", d.id)),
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
            "version": "v4",
            "advisory": format!("{} — v4 operational advisory for phase {}", d.name, d.id),
            "envPrefix": format!("RAGNAROK_P{}_", d.id),
        })
    })
}

pub fn v4_snapshot() -> Value {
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
            "implementation": if t == "energy-grid" { "full" } else { "registry" },
        })).collect::<Vec<_>>(),
        "energyGridVertical": {
            "fromPhase": 611,
            "toPhase": 620,
            "apiPrefix": "/platform/v4/energy-grid",
        },
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V4ActivationRow {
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

pub async fn list_activations(db: &DbPool, phase_id: Option<u32>) -> Result<Vec<V4ActivationRow>> {
    let rows = if let Some(pid) = phase_id {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v4_activations WHERE phase_id = ? ORDER BY activated_at DESC LIMIT 50",
        )
        .bind(pid as i64)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v4_activations ORDER BY activated_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, phase_id, username, note, activated_at)| V4ActivationRow {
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
) -> Result<V4ActivationRow> {
    if phase_payload(phase_id).is_none() {
        return Err(AppError::ValidationError(format!(
            "unknown phase id {phase_id}"
        )));
    }
    let id = Uuid::new_v4().to_string();
    let note = note.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_v4_activations (id, phase_id, username, note) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(phase_id as i64)
    .bind(username)
    .bind(&note)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(V4ActivationRow {
        id,
        phase_id,
        username: username.into(),
        note,
        activated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn phase391_690_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/v4", get(get_v4_snapshot))
        .route("/v4/phases", get(get_v4_phase_list))
        .route("/v4/phases/{id}", get(get_v4_phase_by_id))
        .route("/v4/phases/{id}/activate", post(post_v4_activate))
        .route("/v4/activations", get(get_v4_activations))
}

async fn get_v4_snapshot() -> Json<Value> {
    ok_json(v4_snapshot())
}

async fn get_v4_phase_list(Query(q): Query<PhaseListQuery>) -> Json<Value> {
    let from = q.from.clamp(START_ID, END_ID);
    let to = q.to.clamp(START_ID, END_ID);
    let items: Vec<Value> = registry()
        .iter()
        .filter(|d| d.id >= from && d.id <= to)
        .map(|d| phase_payload(d.id).unwrap_or(json!({})))
        .collect();
    ok_json(json!({ "from": from, "to": to, "count": items.len(), "phases": items }))
}

async fn get_v4_phase_by_id(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<u32>,
) -> Result<Json<Value>> {
    if (crate::ecosystem::biotech_compute::FROM_PHASE..=crate::ecosystem::biotech_compute::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) = crate::ecosystem::biotech_compute::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::climate_carbon::FROM_PHASE..=crate::ecosystem::climate_carbon::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) = crate::ecosystem::climate_carbon::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::telco_5g::FROM_PHASE..=crate::ecosystem::telco_5g::TO_PHASE).contains(&id)
    {
        if let Some(payload) = crate::ecosystem::telco_5g::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::water_utility::FROM_PHASE..=crate::ecosystem::water_utility::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) = crate::ecosystem::water_utility::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::energy_grid::FROM_PHASE..=crate::ecosystem::energy_grid::TO_PHASE)
        .contains(&id)
    {
        let client = state
            .cluster_manager
            .get_client(crate::routes::cluster_opt(&cluster))
            .await
            .ok();
        if let Some(payload) = crate::ecosystem::energy_grid::phase_detail(&state, id, client).await
        {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::finance_trading::FROM_PHASE..=crate::ecosystem::finance_trading::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) = crate::ecosystem::finance_trading::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    if (crate::ecosystem::defense_tactical::FROM_PHASE
        ..=crate::ecosystem::defense_tactical::TO_PHASE)
        .contains(&id)
    {
        if let Some(payload) = crate::ecosystem::defense_tactical::phase_detail(&state, id).await {
            return Ok(ok_json(payload));
        }
    }
    phase_payload(id)
        .map(ok_json)
        .ok_or_else(|| AppError::NotFound(format!("phase {id} not found")))
}

async fn post_v4_activate(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<u32>,
    Json(body): Json<ActivateRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        activate_phase(&state.db, id, &claims.username, body.note).await?,
    ))
}

async fn get_v4_activations(
    State(state): State<AppState>,
    Query(q): Query<ActivateListQuery>,
) -> Result<Json<Value>> {
    Ok(ok_json(list_activations(&state.db, q.phase_id).await?))
}

#[derive(Debug, Deserialize)]
struct ActivateListQuery {
    phase_id: Option<u32>,
}
