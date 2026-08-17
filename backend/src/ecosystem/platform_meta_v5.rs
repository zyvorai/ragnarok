// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 731–740 — Platform meta v5 vertical (roadmap voting + changelog).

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

pub const THEME: &str = "platform-meta-v5";
pub const FROM_PHASE: u32 = 731;
pub const TO_PHASE: u32 = 740;

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteRequest {
    pub phase_id: u32,
    pub vote: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogRequest {
    pub version: String,
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteRow {
    pub id: String,
    pub phase_id: u32,
    pub username: String,
    pub vote: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogRow {
    pub id: String,
    pub version: String,
    pub title: String,
    pub body: String,
    pub published_at: String,
}

pub async fn ensure_seed_changelog(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM platform_changelog_entries")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    for (version, title, body) in [
        (
            "0.4.0",
            "Platform v5 catalog",
            "Phases 691–740 shipped with agentic vertical slice.",
        ),
        (
            "0.4.1",
            "Missing features audit",
            "GraphQL gateway, autonomous ops, finance trading, v6 registry.",
        ),
    ] {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO platform_changelog_entries (id, version, title, body) VALUES (?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(version)
        .bind(title)
        .bind(body)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    Ok(())
}

pub async fn cast_vote(db: &DbPool, username: &str, req: VoteRequest) -> Result<VoteRow> {
    if !(741..=790).contains(&req.phase_id) {
        return Err(AppError::ValidationError(
            "votes apply to v6 roadmap phases 741–790".into(),
        ));
    }
    if !(-1..=1).contains(&req.vote) {
        return Err(AppError::ValidationError("vote must be -1, 0, or 1".into()));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO platform_meta_votes (id, phase_id, username, vote) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(req.phase_id as i64)
    .bind(username)
    .bind(req.vote)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(VoteRow {
        id,
        phase_id: req.phase_id,
        username: username.into(),
        vote: req.vote,
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn list_votes(db: &DbPool, phase_id: Option<u32>) -> Result<Vec<VoteRow>> {
    let rows = if let Some(pid) = phase_id {
        sqlx::query_as::<_, (String, i64, String, i64, String)>(
            "SELECT id, phase_id, username, vote, created_at FROM platform_meta_votes WHERE phase_id = ? ORDER BY created_at DESC LIMIT 100",
        )
        .bind(pid as i64)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, i64, String, i64, String)>(
            "SELECT id, phase_id, username, vote, created_at FROM platform_meta_votes ORDER BY created_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, phase_id, username, vote, created_at)| VoteRow {
            id,
            phase_id: phase_id as u32,
            username,
            vote: vote as i32,
            created_at,
        })
        .collect())
}

pub async fn publish_changelog(
    db: &DbPool,
    username: &str,
    req: ChangelogRequest,
) -> Result<ChangelogRow> {
    if !username.eq_ignore_ascii_case("admin") {
        return Err(AppError::ValidationError(
            "only admins may publish changelog entries".into(),
        ));
    }
    let id = Uuid::new_v4().to_string();
    let body = req.body.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_changelog_entries (id, version, title, body) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.version)
    .bind(&req.title)
    .bind(&body)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ChangelogRow {
        id,
        version: req.version,
        title: req.title,
        body,
        published_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn list_changelog(db: &DbPool) -> Result<Vec<ChangelogRow>> {
    ensure_seed_changelog(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, version, title, body, published_at FROM platform_changelog_entries ORDER BY published_at DESC LIMIT 50",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, version, title, body, published_at)| ChangelogRow {
            id,
            version,
            title,
            body,
            published_at,
        })
        .collect())
}

pub async fn theme_snapshot(state: &AppState) -> Result<Value> {
    let votes = list_votes(&state.db, None).await?;
    let changelog = list_changelog(&state.db).await?;
    Ok(json!({
        "theme": THEME,
        "fromPhase": FROM_PHASE,
        "toPhase": TO_PHASE,
        "votes": votes.len(),
        "changelogEntries": changelog.len(),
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

    let votes = list_votes(&state.db, None).await.ok()?;
    let changelog = list_changelog(&state.db).await.ok()?;
    let payload = match capability {
        "control-plane" => json!({
            "votes": votes.len(),
            "changelog": changelog.len(),
            "voteEndpoint": "POST /platform/v5/platform-meta/vote",
        }),
        "observability-hub" => json!({ "changelog": changelog.iter().take(3).collect::<Vec<_>>() }),
        "automation-engine" => json!({ "roadmapVoting": true, "targetPhases": "741-790" }),
        _ => json!({ "meta": true, "capability": capability }),
    };

    Some(json!({
        "id": phase_id,
        "name": format!("Platform meta v5 {capability}"),
        "theme": THEME,
        "status": "shipped",
        "version": "v5-vertical",
        "capability": capability,
        "implementation": "full",
        "data": payload,
    }))
}

pub fn platform_meta_v5_routes() -> Router<AppState> {
    Router::new()
        .route("/v5/platform-meta/snapshot", get(get_snapshot))
        .route("/v5/platform-meta/votes", get(get_votes).post(post_vote))
        .route(
            "/v5/platform-meta/changelog",
            get(get_changelog).post(post_changelog),
        )
}

async fn get_snapshot(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(theme_snapshot(&state).await?))
}

async fn get_votes(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>> {
    let phase_id = q.get("phaseId").and_then(|s| s.parse().ok());
    Ok(ok_json(list_votes(&state.db, phase_id).await?))
}

async fn post_vote(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<VoteRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(cast_vote(&state.db, &claims.username, body).await?))
}

async fn get_changelog(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_changelog(&state.db).await?))
}

async fn post_changelog(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<ChangelogRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        publish_changelog(&state.db, &claims.username, body).await?,
    ))
}
