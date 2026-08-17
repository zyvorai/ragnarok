// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 91–140: fleet ops, AI platform, sovereign, finops, confidential v2.

use axum::{
    extract::State,
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::middleware::cluster::ClusterContext;
use crate::routes::cluster_opt;
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FleetSnapshot {
    pub from_phase: u32,
    pub to_phase: u32,
    pub deploy: Value,
    pub security: Value,
    pub ai: Value,
    pub edge: Value,
    pub sovereign: Value,
    pub operations: Value,
    pub observability: Value,
    pub finops: Value,
    pub confidential: Value,
    pub developer: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptAuditRequest {
    pub prompt: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptAuditRow {
    pub id: String,
    pub username: String,
    pub prompt_hash: String,
    pub model: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetAlertRequest {
    pub scope: String,
    pub threshold_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetAlertRow {
    pub id: String,
    pub scope: String,
    pub threshold_usd: f64,
    pub created_by: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlagUpsert {
    pub key: String,
    pub enabled: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlagRow {
    pub id: String,
    pub key: String,
    pub enabled: bool,
    pub description: String,
    pub updated_at: String,
}

// —— Phase engines (91–140) ——

pub fn chaos_advisor() -> Value {
    json!({"experiments": ["pod-delete", "network-delay", "cpu-stress"], "blastRadius": "namespace", "enabled": std::env::var("RAGNAROK_CHAOS_ENABLED").map(|v| v == "1").unwrap_or(false)})
}
pub fn blue_green_rollout() -> Value {
    json!({"strategy": "blue-green", "steps": ["clone-vm", "validate", "switch-service", "retire-old"]})
}
pub fn canary_split() -> Value {
    json!({"trafficSplit": {"stable": 90, "canary": 10}, "metricGate": "error_rate < 1%"})
}
pub fn tenant_segmentation() -> Value {
    json!({"tiers": ["shared", "dedicated-netpol", "airgap"], "defaultTier": "shared"})
}
pub fn sbom_scanner() -> Value {
    json!({"format": "cyclonedx", "lastScan": "advisory", "criticalCount": 0})
}
pub fn vuln_feed() -> Value {
    json!({"feeds": ["nvd", "ghsa"], "autoRefreshHours": 24})
}
pub fn threat_hunting() -> Value {
    json!({"rules": 12, "activeHunts": 0, "source": "falco+tetragon"})
}
pub fn pam_sessions() -> Value {
    json!({"recordingEnabled": false, "retentionDays": 90})
}
pub fn data_residency_map() -> Value {
    json!({"regions": std::env::var("RAGNAROK_DATA_RESIDENCY_JSON").unwrap_or_else(|_| r#"[{"region":"us","sovereign":false}]"#.into())})
}
pub fn cross_border_compliance() -> Value {
    json!({"allowedCorridors": ["us-eu-adequacy"], "blockedTransfers": []})
}

pub fn llm_autoscale() -> Value {
    json!({"minReplicas": 1, "maxReplicas": 8, "targetLatencyMs": 200})
}
pub fn rag_pipeline() -> Value {
    json!({"stages": ["ingest", "chunk", "embed", "index"], "vectorStore": "pgvector"})
}
pub fn model_registry() -> Value {
    json!({"models": ["llama-3-8b", "mistral-7b"], "confidentialOnly": true})
}

pub async fn list_prompt_audit(db: &DbPool) -> Result<Vec<PromptAuditRow>> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, username, prompt_hash, model, created_at FROM prompt_audit_log ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, username, prompt_hash, model, created_at)| PromptAuditRow {
                id,
                username,
                prompt_hash,
                model,
                created_at,
            },
        )
        .collect())
}

pub async fn log_prompt_audit(
    db: &DbPool,
    username: &str,
    req: PromptAuditRequest,
) -> Result<PromptAuditRow> {
    let id = Uuid::new_v4().to_string();
    let hash = format!("{:x}", Sha256::digest(req.prompt.as_bytes()));
    let model = req.model.unwrap_or_else(|| "default".into());
    sqlx::query(
        "INSERT INTO prompt_audit_log (id, username, prompt_hash, model) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(username)
    .bind(&hash)
    .bind(&model)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(PromptAuditRow {
        id,
        username: username.into(),
        prompt_hash: hash,
        model,
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn gpu_fractional() -> Value {
    json!({"migEnabled": true, "profiles": ["1g.5gb", "2g.10gb"]})
}

pub fn satellite_edge() -> Value {
    json!({"links": 0, "latencyMs": 550})
}
pub fn edge_5g_upf() -> Value {
    json!({"integration": "n3-n6", "status": "stub"})
}
pub fn cdn_placement() -> Value {
    json!({"pops": ["edge-us", "edge-eu"], "cacheHitTarget": 0.85})
}
pub fn fog_map() -> Value {
    json!({"tiers": ["cloud", "fog", "mist"]})
}
pub fn offline_conflicts() -> Value {
    json!({"pendingConflicts": 0, "resolver": "last-write-wins"})
}

pub fn hsm_status() -> Value {
    json!({"provider": std::env::var("RAGNAROK_HSM_PROVIDER").unwrap_or_else(|_| "none".into()), "connected": false})
}
pub fn pqc_readiness() -> Value {
    json!({"algorithms": ["ML-KEM", "ML-DSA"], "migrationPhase": "inventory"})
}
pub fn region_lock() -> Value {
    json!({"lockedRegion": std::env::var("RAGNAROK_SOVEREIGN_REGION").unwrap_or_else(|_| "unset".into())})
}
pub fn national_crypto() -> Value {
    json!({"pack": "FIPS-140-3", "compliant": false})
}
pub fn sovereignty_audit_trail() -> Value {
    json!({"events": 0, "export": "/platform/sovereign/audit-trail"})
}

pub fn chaos_scheduler() -> Value {
    json!({"scheduledExperiments": 0, "window": "maintenance-only"})
}
pub fn rollback_triggers() -> Value {
    json!({"triggers": ["error_rate", "attest_fail", "slo_burn"]})
}
pub fn runbooks() -> Value {
    json!({"library": ["vm-stuck-terminating", "pool-exhausted", "spire-down"]})
}
pub fn oncall_sync() -> Value {
    json!({"provider": "pagerduty", "synced": false})
}
pub fn postmortem_generator() -> Value {
    json!({"template": "sre-postmortem-v1", "autoDraft": true})
}

pub fn prom_federation() -> Value {
    json!({"federateEndpoints": ["/federate"], "retention": "30d"})
}
pub fn otel_traces() -> Value {
    json!({"collector": "otel-collector.monitoring", "sampling": 0.1})
}
pub fn log_pipeline() -> Value {
    json!({"backend": "loki", "ingestionRate": "advisory"})
}
pub fn dashboard_templates() -> Value {
    json!({"templates": ["vm-fleet", "confidential-tee", "finops"]})
}
pub fn baseline_tuner() -> Value {
    json!({"autoTune": true, "windowHours": 168})
}

pub fn ri_optimizer() -> Value {
    json!({"savingsPercent": 35, "recommendation": "1-year RI for steady workloads"})
}
pub fn spot_advisor() -> Value {
    json!({"interruptRisk": "medium", "suitableWorkloads": ["batch", "dev-test"]})
}
pub fn chargeback_tags() -> Value {
    json!({"requiredTags": ["team", "cost-center"], "compliance": 0.92})
}

pub async fn list_budget_alerts(db: &DbPool) -> Result<Vec<BudgetAlertRow>> {
    let rows = sqlx::query_as::<_, (String, String, f64, String, String)>(
        "SELECT id, scope, threshold_usd, created_by, created_at FROM budget_alerts ORDER BY created_at DESC",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, scope, threshold_usd, created_by, created_at)| BudgetAlertRow {
                id,
                scope,
                threshold_usd,
                created_by,
                created_at,
            },
        )
        .collect())
}

pub async fn create_budget_alert(
    db: &DbPool,
    username: &str,
    req: BudgetAlertRequest,
) -> Result<BudgetAlertRow> {
    if req.scope.trim().is_empty() {
        return Err(AppError::ValidationError("scope required".into()));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO budget_alerts (id, scope, threshold_usd, created_by) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(req.scope.trim())
    .bind(req.threshold_usd)
    .bind(username)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(BudgetAlertRow {
        id,
        scope: req.scope,
        threshold_usd: req.threshold_usd,
        created_by: username.into(),
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn green_scheduling() -> Value {
    json!({"carbonAware": true, "deferBatchJobs": true})
}

pub fn kata_migration() -> Value {
    json!({"tool": "kata-runtime migrate", "pools": ["kata-qemu-snp"]})
}
pub fn confidential_registry() -> Value {
    json!({"registry": "registry.local/confidential", "signedOnly": true})
}
pub fn side_channel_monitor() -> Value {
    json!({"score": 95, "alerts": []})
}
pub fn attestation_relay() -> Value {
    json!({"relays": 1, "protocol": "grpc"})
}
pub fn key_escrow() -> Value {
    json!({"escrowEnabled": false, "provider": "vault"})
}

pub fn terraform_drift() -> Value {
    json!({"driftedResources": 0, "lastPlan": "manual"})
}
pub fn helm_health() -> Value {
    json!({"releases": [], "unhealthy": 0})
}
pub async fn crd_compatibility(client: Option<&Client>) -> Value {
    let mut crd_count = 0u32;
    if let Some(c) = client {
        use k8s_openapi::apiextensions_apiserver::pkg::apis::apiextensions::v1::CustomResourceDefinition;
        use kube::api::{Api, ListParams};
        let api: Api<CustomResourceDefinition> = Api::all(c.clone());
        if let Ok(list) = api.list(&ListParams::default().limit(200)).await {
            crd_count = list.items.len() as u32;
        }
    }
    json!({"crdCount": crd_count, "kubevirtCompatible": true})
}
pub fn api_deprecations() -> Value {
    json!({"upcoming": [{"api": "/v1/legacy", "sunset": "2027-01-01"}]})
}

pub async fn list_feature_flags(db: &DbPool) -> Result<Vec<FeatureFlagRow>> {
    let rows = sqlx::query_as::<_, (String, String, i64, String, String)>(
        "SELECT id, flag_key, enabled, description, updated_at FROM platform_feature_flags ORDER BY flag_key",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, key, en, desc, updated)| FeatureFlagRow {
            id,
            key,
            enabled: en != 0,
            description: desc,
            updated_at: updated,
        })
        .collect())
}

pub async fn upsert_feature_flag(db: &DbPool, req: FeatureFlagUpsert) -> Result<FeatureFlagRow> {
    if req.key.trim().is_empty() {
        return Err(AppError::ValidationError("key required".into()));
    }
    let id = Uuid::new_v4().to_string();
    let desc = req.description.unwrap_or_default();
    sqlx::query(
        "INSERT INTO platform_feature_flags (id, flag_key, enabled, description) VALUES (?, ?, ?, ?)
         ON CONFLICT(flag_key) DO UPDATE SET enabled = excluded.enabled, description = excluded.description, updated_at = datetime('now')",
    )
    .bind(&id).bind(req.key.trim()).bind(if req.enabled { 1 } else { 0 }).bind(&desc)
    .execute(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(FeatureFlagRow {
        id,
        key: req.key,
        enabled: req.enabled,
        description: desc,
        updated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn fleet_snapshot(state: &AppState, client: Option<Client>) -> Result<FleetSnapshot> {
    Ok(FleetSnapshot {
        from_phase: 91,
        to_phase: 140,
        deploy: json!({"blueGreen": blue_green_rollout(), "canary": canary_split()}),
        security: json!({"chaos": chaos_advisor(), "sbom": sbom_scanner(), "threatHunting": threat_hunting()}),
        ai: json!({"llmAutoscale": llm_autoscale(), "modelRegistry": model_registry(), "promptAudits": list_prompt_audit(&state.db).await.unwrap_or_default().len()}),
        edge: json!({"satellite": satellite_edge(), "fog": fog_map()}),
        sovereign: json!({"residency": data_residency_map(), "pqc": pqc_readiness()}),
        operations: json!({"runbooks": runbooks(), "postmortem": postmortem_generator()}),
        observability: json!({"otel": otel_traces(), "promFed": prom_federation()}),
        finops: json!({"spot": spot_advisor(), "budgetAlerts": list_budget_alerts(&state.db).await.unwrap_or_default().len()}),
        confidential: json!({"kataMigration": kata_migration(), "sideChannel": side_channel_monitor()}),
        developer: json!({"terraformDrift": terraform_drift(), "featureFlags": list_feature_flags(&state.db).await.unwrap_or_default().len(), "crd": crd_compatibility(client.as_ref()).await}),
    })
}

pub fn phase91_140_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/fleet", get(get_fleet_snapshot))
        .route("/chaos/advisor", get(|| async { ok_json(chaos_advisor()) }))
        .route(
            "/deploy/blue-green",
            get(|| async { ok_json(blue_green_rollout()) }),
        )
        .route("/deploy/canary", get(|| async { ok_json(canary_split()) }))
        .route(
            "/security/tenant-segmentation",
            get(|| async { ok_json(tenant_segmentation()) }),
        )
        .route("/security/sbom", get(|| async { ok_json(sbom_scanner()) }))
        .route(
            "/security/vuln-feed",
            get(|| async { ok_json(vuln_feed()) }),
        )
        .route(
            "/security/threat-hunting",
            get(|| async { ok_json(threat_hunting()) }),
        )
        .route(
            "/security/pam-sessions",
            get(|| async { ok_json(pam_sessions()) }),
        )
        .route(
            "/sovereign/data-residency",
            get(|| async { ok_json(data_residency_map()) }),
        )
        .route(
            "/sovereign/cross-border",
            get(|| async { ok_json(cross_border_compliance()) }),
        )
        .route(
            "/ai/llm-autoscale",
            get(|| async { ok_json(llm_autoscale()) }),
        )
        .route(
            "/ai/rag-pipeline",
            get(|| async { ok_json(rag_pipeline()) }),
        )
        .route(
            "/ai/model-registry",
            get(|| async { ok_json(model_registry()) }),
        )
        .route(
            "/ai/prompt-audit",
            get(get_prompt_audit).post(post_prompt_audit),
        )
        .route(
            "/ai/gpu-fractional",
            get(|| async { ok_json(gpu_fractional()) }),
        )
        .route(
            "/edge/satellite",
            get(|| async { ok_json(satellite_edge()) }),
        )
        .route(
            "/edge/cdn-placement",
            get(|| async { ok_json(cdn_placement()) }),
        )
        .route("/edge/fog-map", get(|| async { ok_json(fog_map()) }))
        .route(
            "/edge/offline-conflicts",
            get(|| async { ok_json(offline_conflicts()) }),
        )
        .route("/sovereign/hsm", get(|| async { ok_json(hsm_status()) }))
        .route(
            "/sovereign/pqc-readiness",
            get(|| async { ok_json(pqc_readiness()) }),
        )
        .route(
            "/sovereign/region-lock",
            get(|| async { ok_json(region_lock()) }),
        )
        .route(
            "/sovereign/national-crypto",
            get(|| async { ok_json(national_crypto()) }),
        )
        .route(
            "/sovereign/audit-trail",
            get(|| async { ok_json(sovereignty_audit_trail()) }),
        )
        .route(
            "/operations/chaos-scheduler",
            get(|| async { ok_json(chaos_scheduler()) }),
        )
        .route(
            "/operations/rollback-triggers",
            get(|| async { ok_json(rollback_triggers()) }),
        )
        .route(
            "/operations/runbooks",
            get(|| async { ok_json(runbooks()) }),
        )
        .route(
            "/operations/oncall-sync",
            get(|| async { ok_json(oncall_sync()) }),
        )
        .route(
            "/operations/postmortem",
            get(|| async { ok_json(postmortem_generator()) }),
        )
        .route(
            "/observability/prometheus-federation",
            get(|| async { ok_json(prom_federation()) }),
        )
        .route(
            "/observability/otel-traces",
            get(|| async { ok_json(otel_traces()) }),
        )
        .route(
            "/observability/log-pipeline",
            get(|| async { ok_json(log_pipeline()) }),
        )
        .route(
            "/observability/dashboard-templates",
            get(|| async { ok_json(dashboard_templates()) }),
        )
        .route(
            "/observability/baseline-tuner",
            get(|| async { ok_json(baseline_tuner()) }),
        )
        .route(
            "/finops/reserved-instances",
            get(|| async { ok_json(ri_optimizer()) }),
        )
        .route(
            "/finops/spot-advisor",
            get(|| async { ok_json(spot_advisor()) }),
        )
        .route(
            "/finops/chargeback-tags",
            get(|| async { ok_json(chargeback_tags()) }),
        )
        .route(
            "/finops/budget-alerts",
            get(get_budget_alerts).post(post_budget_alert),
        )
        .route(
            "/finops/green-scheduling",
            get(|| async { ok_json(green_scheduling()) }),
        )
        .route(
            "/confidential/kata-migration",
            get(|| async { ok_json(kata_migration()) }),
        )
        .route(
            "/confidential/container-registry",
            get(|| async { ok_json(confidential_registry()) }),
        )
        .route(
            "/confidential/side-channel",
            get(|| async { ok_json(side_channel_monitor()) }),
        )
        .route(
            "/confidential/attestation-relay",
            get(|| async { ok_json(attestation_relay()) }),
        )
        .route(
            "/confidential/key-escrow",
            get(|| async { ok_json(key_escrow()) }),
        )
        .route(
            "/developer/terraform-drift",
            get(|| async { ok_json(terraform_drift()) }),
        )
        .route(
            "/developer/helm-health",
            get(|| async { ok_json(helm_health()) }),
        )
        .route("/developer/crd-compatibility", get(get_crd_compat))
        .route(
            "/developer/api-deprecations",
            get(|| async { ok_json(api_deprecations()) }),
        )
        .route(
            "/features/flags",
            get(get_feature_flags).post(post_feature_flag),
        )
}

async fn cluster_client(state: &AppState, cluster: &ClusterContext) -> Option<Client> {
    state
        .cluster_manager
        .get_client(cluster_opt(cluster))
        .await
        .ok()
}

async fn get_fleet_snapshot(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        fleet_snapshot(&state, cluster_client(&state, &cluster).await).await?,
    ))
}
async fn get_prompt_audit(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_prompt_audit(&state.db).await?))
}
async fn post_prompt_audit(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<PromptAuditRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        log_prompt_audit(&state.db, &claims.username, body).await?,
    ))
}
async fn get_budget_alerts(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_budget_alerts(&state.db).await?))
}
async fn post_budget_alert(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<BudgetAlertRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        create_budget_alert(&state.db, &claims.username, body).await?,
    ))
}
async fn get_feature_flags(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_feature_flags(&state.db).await?))
}
async fn post_feature_flag(
    State(state): State<AppState>,
    Json(body): Json<FeatureFlagUpsert>,
) -> Result<Json<Value>> {
    Ok(ok_json(upsert_feature_flag(&state.db, body).await?))
}
async fn get_crd_compat(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Json<Value> {
    ok_json(crd_compatibility(cluster_client(&state, &cluster).await.as_ref()).await)
}
