// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 191–390 (200 phases) — registry-driven v3 platform catalog.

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

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone)]
struct PhaseDef {
    id: u32,
    name: &'static str,
    theme: &'static str,
    summary: &'static str,
}

static REGISTRY: OnceLock<Vec<PhaseDef>> = OnceLock::new();

fn registry() -> &'static [PhaseDef] {
    REGISTRY.get_or_init(build_registry)
}

fn build_registry() -> Vec<PhaseDef> {
    let blocks: &[(&str, &[&str])] = &[
        (
            "quantum",
            &[
                "Quantum qubit pool advisor",
                "Error correction code selector",
                "Quantum key distribution hub",
                "Hybrid classical-quantum scheduler",
                "Quantum-safe TLS migration",
                "QPU utilization profiler",
                "Entanglement network topology",
                "Quantum job queue manager",
                "Noise model calibrator",
                "Quantum circuit compiler stub",
                "Quantum VM placement",
                "Qubit coherence monitor",
                "Quantum attestation bridge",
                "Post-quantum VM boot policy",
                "Quantum storage tier advisor",
                "Quantum networking latency map",
                "QPU thermal management",
                "Quantum workload cost model",
                "Quantum dev kit integration",
                "Quantum readiness score",
            ],
        ),
        (
            "ai-v3",
            &[
                "Multimodal model router",
                "Fine-tune pipeline orchestrator",
                "Embedding cache tiering",
                "Vector DB sharding advisor",
                "LLM guardrail policy engine",
                "Prompt injection detector",
                "Model A/B experiment hub",
                "Synthetic data generator",
                "AI bias audit scanner",
                "Token budget allocator",
                "Agent memory store sync",
                "Tool-use safety envelope",
                "Retrieval quality scorer",
                "Hallucination risk index",
                "Model distillation advisor",
                "Edge LLM quantizer",
                "GPU KV-cache optimizer",
                "Inference batch scheduler",
                "AI SLA cost predictor",
                "Foundation model catalog v3",
            ],
        ),
        (
            "federation",
            &[
                "Global cluster mesh registry",
                "Cross-cloud VM federation",
                "Federated identity bridge",
                "Multi-region control plane",
                "Geo-replicated etcd advisor",
                "Federated secrets vault",
                "Cross-cluster VM mobility",
                "Global DNS anycast map",
                "Federated policy sync",
                "Inter-cluster service mesh",
                "Federated backup orchestrator",
                "Global capacity auction",
                "Cross-border latency SLO",
                "Federated audit correlation",
                "Multi-tenant federation hub",
                "Partner cluster onboarding",
                "Federated cost rollup",
                "Global incident fan-out",
                "Federated trust domain map",
                "Planet-scale placement engine",
            ],
        ),
        (
            "compliance-v",
            &[
                "NIST 800-53 control mapper",
                "CMMC level readiness",
                "GDPR data subject workflow",
                "CCPA privacy request hub",
                "SOX ITGC automation",
                "Basel III ops resilience",
                "SWIFT CSP checklist",
                "NERC CIP energy pack",
                "FDA 21 CFR Part 11",
                "GxP validation advisor",
                "FISMA moderate controls",
                "CJIS law enforcement pack",
                "ITAR export control scan",
                "DORA resilience report",
                "NIS2 directive mapper",
                "Essential eight maturity",
                "Cyber insurance readiness",
                "Third-party risk scoring",
                "Compliance evidence locker",
                "Audit-ready export bundle",
            ],
        ),
        (
            "runtime",
            &[
                "Firecracker microVM advisor",
                "gVisor sandbox profiler",
                "Kata confidential pools v2",
                "Cloud Hypervisor compatibility",
                "Crosvm workload placement",
                "Runtime class auto-selector",
                "VM vs container advisor",
                "Unikernel experiment stub",
                "WASM workload isolation",
                "Seccomp profile generator",
                "AppArmor template library",
                "SELinux policy advisor",
                "Rootless KubeVirt mode",
                "Nested virtualization check",
                "CPU feature flag matcher",
                "Hugepages allocation advisor",
                "NUMA topology placement",
                "CPU pinning recommender",
                "Realtime kernel VM profile",
                "Mixed-runtime fleet score",
            ],
        ),
        (
            "data",
            &[
                "Lakehouse ingestion hub",
                "CDC stream connector map",
                "Data mesh domain registry",
                "Schema registry governance",
                "PII classification scanner",
                "Data lineage graph export",
                "Column-level encryption map",
                "Query cost optimizer",
                "Warehouse auto-scaling v2",
                "Iceberg table maintenance",
                "Delta lake vacuum advisor",
                "Streaming Flink placement",
                "Spark on KubeVirt advisor",
                "ETL job dependency graph",
                "Data quality rule engine",
                "Master data sync hub",
                "Retention policy enforcer",
                "Cross-region replication map",
                "Analytics sandbox quota",
                "Data catalog search API",
            ],
        ),
        (
            "partner",
            &[
                "ISV marketplace onboarding",
                "Partner API key portal",
                "Revenue share metering",
                "Co-sell opportunity tracker",
                "Partner SLA dashboard",
                "White-label theme pack",
                "Embedded console SDK",
                "Partner webhook relay",
                "Certification test suite",
                "Partner support escalation",
                "Marketplace listing review",
                "Partner tier benefits map",
                "Solution template exchange",
                "Partner training catalog",
                "Lead registration sync",
                "Partner NFR environment",
                "Joint customer success hub",
                "Partner incident bridge",
                "Co-marketing asset library",
                "Partner health score",
            ],
        ),
        (
            "orchestration",
            &[
                "Cross-plane workflow engine",
                "Event-driven automation bus",
                "Temporal workflow adapter",
                "Argo Events integration",
                "Tekton pipeline advisor",
                "Cross-cluster job scheduler",
                "Batch queue priority engine",
                "Cron fleet harmonizer",
                "Dependency-aware rollout",
                "Human approval gate API",
                "Automation dry-run sandbox",
                "Workflow version manager",
                "Saga compensation planner",
                "State machine visualizer",
                "Playbook parameter store",
                "Automation RBAC matrix",
                "Workflow cost attribution",
                "Failure replay debugger",
                "Multi-tenant workflow isolation",
                "Orchestration SLA tracker",
            ],
        ),
        (
            "aiops",
            &[
                "Autonomous remediation v3",
                "Predictive incident radar",
                "Topology-aware alerting",
                "Noise reduction ML filter",
                "Alert correlation v3",
                "Runbook auto-matcher",
                "ChatOps command guard",
                "On-call fatigue index",
                "MTTR trend forecaster",
                "Change risk predictor",
                "Deployment canary analyzer",
                "Service dependency heatmap",
                "Capacity what-if simulator",
                "Observability cost optimizer",
                "Metric cardinality guard",
                "Log sampling advisor",
                "Trace tail sampling v2",
                "Dashboard drift detector",
                "SLO auto-tuner v3",
                "AIOps maturity score",
            ],
        ),
        (
            "platform-meta",
            &[
                "Platform API gateway v3",
                "Multi-tenant API quotas",
                "Developer portal CMS",
                "SDK codegen pipeline v3",
                "Breaking change notifier",
                "Platform changelog feed",
                "Feature sunset calendar",
                "Platform telemetry consent",
                "User preference center",
                "Accessibility audit hub",
                "Localization pack manager",
                "Platform theme tokens API",
                "Mobile companion API",
                "Offline mode sync pack",
                "Platform extension SDK",
                "Plugin signing pipeline v2",
                "Marketplace revenue API",
                "Platform health north star",
                "Roadmap voting portal",
                "Platform v4 preview gate",
            ],
        ),
    ];

    let mut out = Vec::with_capacity(200);
    let mut id = 191u32;
    for (theme, names) in blocks {
        for name in *names {
            out.push(PhaseDef {
                id,
                name,
                theme,
                summary: name,
            });
            id += 1;
        }
    }
    out
}

pub fn catalog_entries() -> Vec<PhaseEntry> {
    registry()
        .iter()
        .map(|d| PhaseEntry {
            id: d.id,
            name: d.name.into(),
            theme: d.theme.into(),
            status: PhaseStatus::Shipped,
            api_path: Some(format!("/platform/v3/phases/{}", d.id)),
            summary: d.summary.into(),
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
            "version": "v3",
            "advisory": format!("{} — operational advisory stub for phase {}", d.name, d.id),
            "envPrefix": format!("RAGNAROK_P{}_", d.id),
            "docs": format!("docs/ROADMAP-PHASES-16-65.md#phase-{}", d.id),
        })
    })
}

pub fn v3_snapshot() -> Value {
    let mut by_theme: std::collections::BTreeMap<&str, Vec<u32>> =
        std::collections::BTreeMap::new();
    for d in registry() {
        by_theme.entry(d.theme).or_default().push(d.id);
    }
    json!({
        "fromPhase": 191,
        "toPhase": 390,
        "total": registry().len(),
        "themes": by_theme.iter().map(|(t, ids)| json!({"theme": t, "count": ids.len(), "from": ids.first(), "to": ids.last()})).collect::<Vec<_>>(),
        "sampleEndpoints": ["/platform/v3/phases/191", "/platform/v3/phases/390"],
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V3ActivationRow {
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
    191
}
fn default_to() -> u32 {
    390
}

pub async fn list_activations(db: &DbPool, phase_id: Option<u32>) -> Result<Vec<V3ActivationRow>> {
    let rows = if let Some(pid) = phase_id {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v3_activations WHERE phase_id = ? ORDER BY activated_at DESC LIMIT 50",
        )
        .bind(pid as i64)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, (String, i64, String, String, String)>(
            "SELECT id, phase_id, username, note, activated_at FROM platform_v3_activations ORDER BY activated_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, phase_id, username, note, activated_at)| V3ActivationRow {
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
) -> Result<V3ActivationRow> {
    if phase_payload(phase_id).is_none() {
        return Err(AppError::ValidationError(format!(
            "unknown phase id {phase_id}"
        )));
    }
    let id = Uuid::new_v4().to_string();
    let note = note.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_v3_activations (id, phase_id, username, note) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(phase_id as i64)
    .bind(username)
    .bind(&note)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(V3ActivationRow {
        id,
        phase_id,
        username: username.into(),
        note,
        activated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn phase191_390_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/v3", get(get_v3_snapshot))
        .route("/v3/phases", get(get_v3_phase_list))
        .route("/v3/phases/{id}", get(get_v3_phase_by_id))
        .route("/v3/phases/{id}/activate", post(post_v3_activate))
        .route("/v3/activations", get(get_v3_activations))
}

async fn get_v3_snapshot() -> Json<Value> {
    ok_json(v3_snapshot())
}

async fn get_v3_phase_list(Query(q): Query<PhaseListQuery>) -> Json<Value> {
    let items: Vec<Value> = registry()
        .iter()
        .filter(|d| d.id >= q.from && d.id <= q.to)
        .map(|d| phase_payload(d.id).unwrap_or(json!({})))
        .collect();
    ok_json(json!({ "from": q.from, "to": q.to, "count": items.len(), "phases": items }))
}

async fn get_v3_phase_by_id(Path(id): Path<u32>) -> Result<Json<Value>> {
    phase_payload(id)
        .map(ok_json)
        .ok_or_else(|| AppError::NotFound(format!("phase {id} not found")))
}

async fn post_v3_activate(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<u32>,
    Json(body): Json<ActivateRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        activate_phase(&state.db, id, &claims.username, body.note).await?,
    ))
}

async fn get_v3_activations(
    State(state): State<AppState>,
    Query(q): Query<ActivateListQuery>,
) -> Result<Json<Value>> {
    Ok(ok_json(list_activations(&state.db, q.phase_id).await?))
}

#[derive(Debug, Deserialize)]
struct ActivateListQuery {
    phase_id: Option<u32>,
}
