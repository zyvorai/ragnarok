// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Intelligence engine API routes.

use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use serde::Deserialize;

use crate::error::{AppError, Result};
use crate::intelligence::explainable::{
    from_anomaly, from_cost_recommendation, from_resource_recommendation,
};
use crate::intelligence::{
    copilot::CopilotOrchestrator, engines::load_or_build_graph, CapacityMarketplaceEngine,
    DigitalTwinEngine, DriftRemediationEngine, FederationEngine, ForecastEngine,
    MigrationRiskEngine, PlacementEngine, SelfTuningEngine,
};
use crate::middleware::cluster::ClusterContext;
use crate::routes::{
    cluster_opt, namespace_scope_for_claims, parse_vm_id_for_claims, vm_list_scope_for_claims,
};
use crate::services::auth_service::Claims;
use crate::services::incident_service::IncidentService;
use crate::AppState;

#[derive(Clone)]
pub struct IntelligenceState;

impl Default for IntelligenceState {
    fn default() -> Self {
        Self::new()
    }
}

impl IntelligenceState {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, Deserialize)]
pub struct CopilotAskRequest {
    pub question: String,
    pub vm_id: Option<String>,
    pub incident_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MigrationRiskQuery {
    pub target_node: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlacementRequest {
    pub vm_id: String,
    pub candidates: Option<Vec<String>>,
    pub confidential: Option<crate::confidential::ConfidentialVmSpec>,
}

pub fn intelligence_routes() -> Router<AppState> {
    Router::new()
        .route("/copilot/ask", post(copilot_ask))
        .route("/incidents/{id}/graph", get(incident_graph))
        .route("/forecast/cluster", get(cluster_forecast))
        .route("/migrations/{id}/risk", get(migration_risk))
        .route("/recommendations/{id}", get(vm_recommendations))
        .route("/anomalies", get(batch_anomalies))
        .route("/placement/score", post(placement_score))
        .route("/placement/confidential", post(placement_confidential))
        .route("/drift/{id}/plan", post(drift_plan))
        .route("/twin/simulate", post(twin_simulate))
        .route("/federation/summary", get(federation_summary))
        .route("/capacity/marketplace", get(capacity_marketplace))
        .route("/self-tuning/status", get(self_tuning_status))
        .route("/features/{feature}", get(preview_feature))
        .merge(crate::routes::ecosystem::ecosystem_intelligence_routes())
}

async fn copilot_ask(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Json(body): Json<CopilotAskRequest>,
) -> Result<Json<crate::intelligence::types::CopilotResponse>> {
    let resp = CopilotOrchestrator::ask(
        &state,
        &state.config,
        cluster_opt(&cluster),
        &claims.sub,
        body.question,
        body.vm_id,
        body.incident_id,
    )
    .await?;
    Ok(Json(resp))
}

async fn incident_graph(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<crate::intelligence::types::IncidentGraph>> {
    let scope = namespace_scope_for_claims(&claims, &state.config.default_namespace);
    let incident_service = IncidentService::new(state.cluster_manager.clone());
    let graph = load_or_build_graph(
        &state.db,
        &incident_service,
        cluster_opt(&cluster),
        scope,
        &id,
    )
    .await?;
    Ok(Json(graph))
}

async fn cluster_forecast(
    State(state): State<AppState>,
) -> Result<Json<crate::intelligence::types::ClusterIntelligenceForecast>> {
    let forecast = ForecastEngine::forecast_cluster(&state.metrics_service).await?;
    Ok(Json(forecast))
}

async fn migration_risk(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Query(q): Query<MigrationRiskQuery>,
) -> Result<Json<crate::intelligence::types::MigrationRiskAssessment>> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let assessment = MigrationRiskEngine::assess(
        state.cluster_manager.clone(),
        &state.migration_service,
        &state.metrics_service,
        cluster_opt(&cluster),
        &namespace,
        &name,
        q.target_node.as_deref(),
    )
    .await?;
    Ok(Json(assessment))
}

async fn vm_recommendations(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Vec<crate::intelligence::types::ExplainableRecommendation>>> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let scope = vm_list_scope_for_claims(&claims, &state.config.default_namespace);
    let vms = state.vm_service.list_vms_with_scope(None, scope).await?;
    let vm = vms
        .into_iter()
        .find(|v| v.name == name && v.namespace == namespace)
        .ok_or_else(|| AppError::NotFound(format!("VM {} not found", id)))?;

    let mut out = Vec::new();
    if let Ok(rec) = state
        .ai_state
        .resource_optimizer
        .analyze_and_recommend(&vm, &state.metrics_service)
        .await
    {
        out.push(from_resource_recommendation(&rec));
    }
    if let Ok(anomalies) = state
        .ai_state
        .anomaly_detector
        .detect_anomalies(&vm.name, &state.metrics_service)
        .await
    {
        for a in anomalies {
            out.push(from_anomaly(&a));
        }
    }
    let memory_gb = parse_memory_gi(&vm.memory);
    let storage_gb = 20.0;
    if let Ok(cost) = state
        .ai_state
        .cost_optimizer
        .analyze_vm_cost(&vm.name, vm.cpu, memory_gb, storage_gb)
        .await
    {
        for r in cost.recommendations {
            out.push(from_cost_recommendation(&r));
        }
    }
    Ok(Json(out))
}

#[derive(Debug, Deserialize)]
pub struct AnomaliesQuery {
    pub vm_names: Option<String>,
}

async fn batch_anomalies(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<AnomaliesQuery>,
) -> Result<Json<Vec<crate::intelligence::types::ExplainableRecommendation>>> {
    let scope = vm_list_scope_for_claims(&claims, &state.config.default_namespace);
    let vms = state.vm_service.list_vms_with_scope(None, scope).await?;
    let names: Vec<String> = if let Some(ref list) = q.vm_names {
        list.split(',').map(|s| s.trim().to_string()).collect()
    } else {
        vms.iter().map(|v| v.name.clone()).collect()
    };

    let mut out = Vec::new();
    for name in names.iter().take(50) {
        let ns = vms
            .iter()
            .find(|v| v.name == *name)
            .map(|v| v.namespace.clone())
            .unwrap_or_else(|| state.config.default_namespace.clone());
        let vm_id = format!("{}/{}", ns, name);
        if let Ok(anomalies) = state
            .ai_state
            .anomaly_detector
            .detect_anomalies(name, &state.metrics_service)
            .await
        {
            for a in anomalies {
                let mut rec = from_anomaly(&a);
                if let Ok(Some((mean, std))) =
                    crate::intelligence::store::BaselineStore::get_baseline(
                        &state.db,
                        &vm_id,
                        "cpu_percent",
                    )
                    .await
                {
                    rec.label = crate::intelligence::types::IntelligenceLabel::Learned;
                    rec.evidence.push(crate::intelligence::types::EvidenceRef {
                        kind: "baseline".to_string(),
                        label: "Learned CPU baseline".to_string(),
                        detail: serde_json::json!({ "mean": mean, "std": std }),
                    });
                }
                out.push(rec);
            }
        }
    }
    Ok(Json(out))
}

async fn placement_score(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Json(body): Json<PlacementRequest>,
) -> Result<Json<crate::intelligence::types::PlacementResult>> {
    let result = PlacementEngine::score_nodes(
        state.cluster_manager.clone(),
        cluster_opt(&cluster),
        &body.vm_id,
        body.candidates,
    )
    .await?;
    Ok(Json(result))
}

async fn placement_confidential(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Json(body): Json<PlacementRequest>,
) -> Result<Json<crate::intelligence::types::PlacementResult>> {
    let result = PlacementEngine::score_nodes_confidential(
        state.cluster_manager.clone(),
        cluster_opt(&cluster),
        &body.vm_id,
        body.candidates,
        body.confidential.as_ref(),
    )
    .await?;
    Ok(Json(result))
}

async fn drift_plan(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<crate::intelligence::types::DriftRemediationPlan>> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let plan = DriftRemediationEngine::plan(
        state.cluster_manager.clone(),
        cluster_opt(&cluster),
        &namespace,
        &name,
    )
    .await?;
    Ok(Json(plan))
}

async fn twin_simulate(
    State(state): State<AppState>,
    Json(body): Json<crate::intelligence::types::TwinSimulationRequest>,
) -> Result<Json<crate::intelligence::types::TwinSimulationResult>> {
    let result = DigitalTwinEngine::simulate(&state.metrics_service, &body).await?;
    Ok(Json(result))
}

async fn federation_summary(
    State(state): State<AppState>,
) -> Result<Json<crate::intelligence::types::FederationSummary>> {
    let incident_service = IncidentService::new(state.cluster_manager.clone());
    let summary =
        FederationEngine::summary(&state.db, &state.metrics_service, &incident_service).await?;
    Ok(Json(summary))
}

async fn capacity_marketplace(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<crate::intelligence::types::CapacityMarketplace>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    let market = CapacityMarketplaceEngine::marketplace(client).await?;
    Ok(Json(market))
}

async fn self_tuning_status(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<crate::intelligence::types::SelfTuningStatus>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    let status = SelfTuningEngine::status(&state.metrics_service, client).await?;
    Ok(Json(status))
}

fn parse_memory_gi(mem: &str) -> f64 {
    if let Some(gi) = mem.strip_suffix("Gi") {
        gi.parse().unwrap_or(4.0)
    } else if let Some(mi) = mem.strip_suffix("Mi") {
        mi.parse::<f64>().unwrap_or(4096.0) / 1024.0
    } else {
        4.0
    }
}

async fn preview_feature(
    Path(feature): Path<String>,
) -> Json<crate::intelligence::types::PreviewFeatureResponse> {
    Json(feature_status(&feature))
}

/// Pure lookup backing `GET /intelligence/features/{feature}` -- no I/O, so it's cheap
/// to call in bulk (e.g. from the confidential hub bundle endpoint) without a network
/// round trip per feature.
pub(crate) fn feature_status(feature: &str) -> crate::intelligence::types::PreviewFeatureResponse {
    let (status, message) = match feature {
        "spiffe" | "spire" => (
            "available",
            "SPIRE install path: deploy/confidential/spire/ — GET /confidential/spire/status",
        ),
        "gpu-snp" | "kata-clh-gpu-snp" => (
            "available",
            "GPU TEE RuntimeClass kata-clh-gpu-snp — deploy/confidential/kata-clh-gpu/runtime-classes.yaml",
        ),
        "side-channel" => (
            "available",
            "Side-channel defense scoring in trust composite (debug, SMT, measured boot, network isolation, tenancy).",
        ),
        "ai-trust-engine" => (
            "available",
            "Automated quarantine/revoke via RAGNAROK_TRUST_ENFORCE=1 or POST /confidential/trust/enforce",
        ),
        "unified-preflight" => (
            "available",
            "Unified preflight via POST /confidential/preflight (GuestKit + trust policy checks only).",
        ),
        "kata-helm" | "confidential-kata" | "kata-containers" => (
            "available",
            "Kata / CoCo: ./scripts/install-confidential-kata.sh — GET /confidential/kata/catalog",
        ),
        "composite-fabric" => (
            "available",
            "Full stack: ./scripts/install-confidential-fabric.sh — Kata + SPIRE + optional backend enable",
        ),
        "governance-enforcement" | "trust-domains" => (
            "available",
            "Trust domain pool enforcement on VM create, Kata workloads, and scheduler admit/webhook",
        ),
        "audit-export" | "confidential-audit" => (
            "available",
            "Confidential audit log with NDJSON export — GET /governance/confidential-audit/export",
        ),
        "operator-sync" | "runtime-pool-operator" => (
            "available",
            "Operator reconciles RuntimePool status, node labels, leader election, stale label cleanup",
        ),
        "capacity-marketplace" => (
            "available",
            "Advisory runtime pool capacity ranking — GET /intelligence/capacity/marketplace",
        ),
        "self-tuning" => (
            "available",
            "Self-tuning signals from metrics, pools, SPIRE — GET /intelligence/self-tuning/status",
        ),
        "platform-summary" | "platform-health" => (
            "available",
            "Confidential platform rollup — GET /confidential/platform/summary",
        ),
        "trust-policy-validate" | "trust-policy" => (
            "available",
            "Dry-run trust policy JSON — POST /confidential/trust-policy/validate",
        ),
        "operator-production" | "instance-conditions" => (
            "available",
            "Operator sets RagnarokInstance BackendReady/FrontendReady/Reconciled conditions",
        ),
        "ansible" | "ansible-modules" => (
            "available",
            "Ansible collection zyvor.ragnarok — ansible/playbooks/confidential-fabric.yml",
        ),
        "phase-catalog" | "roadmap-phases" => (
            "available",
            "50-phase ecosystem catalog — GET /platform/phases (phases 16–65)",
        ),
        "compliance-report" => (
            "available",
            "Automated compliance checklist — GET /platform/compliance/report",
        ),
        "template-marketplace" | "plugin-marketplace" => (
            "available",
            "Marketplace catalogs — GET /platform/templates/marketplace and /platform/plugins/marketplace",
        ),
        "dr-automation" => (
            "available",
            "Velero DR readiness — GET /backups/dr/status",
        ),
        "multicloud-inventory" => (
            "available",
            "AWS/Azure/GCP stubs — GET /platform/multicloud/inventory",
        ),
        "vscode-extension" => (
            "available",
            "VS Code extension scaffold — vscode/ragnarok/",
        ),
        "go-sdk" => (
            "available",
            "Go client — sdk/go/ragnarok/",
        ),
        "monitoring-dashboards" => (
            "available",
            "Built-in dashboard catalog — GET /observability/dashboards",
        ),
        _ => (
            "unknown",
            "Feature not recognized. Try: spiffe, gpu-snp, side-channel, ai-trust-engine, unified-preflight.",
        ),
    };
    crate::intelligence::types::PreviewFeatureResponse {
        feature: feature.to_string(),
        status: status.to_string(),
        message: message.to_string(),
    }
}
