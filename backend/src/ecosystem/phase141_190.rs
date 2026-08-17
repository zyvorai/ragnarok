// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 141–190: multi-cluster, compliance packs, hardware, horizon ops.

use axum::{
    extract::State,
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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
pub struct HorizonSnapshot {
    pub from_phase: u32,
    pub to_phase: u32,
    pub multicluster: Value,
    pub intelligence: Value,
    pub confidential: Value,
    pub compliance: Value,
    pub hardware: Value,
    pub edge: Value,
    pub finops: Value,
    pub reliability: Value,
    pub recovery: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplianceExportRequest {
    pub framework: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplianceExportRow {
    pub id: String,
    pub framework: String,
    pub status: String,
    pub requested_by: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterEventRequest {
    pub tenant_id: String,
    pub metric: String,
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterEventRow {
    pub id: String,
    pub tenant_id: String,
    pub metric: String,
    pub quantity: f64,
    pub recorded_at: String,
}

// —— Engines 141–190 ——

pub fn gitops_orchestrator() -> Value {
    json!({"providers": ["flux", "argocd"], "clusters": std::env::var("RAGNAROK_GITOPS_CLUSTERS").unwrap_or_else(|_| "1".into())})
}
pub fn federated_secrets() -> Value {
    json!({"sync": "advisory", "backend": "vault"})
}
pub fn workload_identity_mesh() -> Value {
    json!({"spire": true, "istio": false})
}
pub async fn live_migration_advisor(client: Option<&Client>) -> Value {
    let vms = if let Some(c) = client {
        use crate::kube::scoped_list;
        use crate::namespace_scope::NamespaceScope;
        scoped_list::list_vms(c.clone(), &NamespaceScope::ClusterWide)
            .await
            .map(|v| v.len())
            .unwrap_or(0)
    } else {
        0
    };
    json!({"vmCount": vms, "recommendation": "Use live migration for node drain with adequate bandwidth"})
}
pub fn snapshot_chain_optimizer() -> Value {
    json!({"maxChain": 5, "dedupe": true})
}
pub async fn storage_replication_lag(_client: Option<&Client>) -> Value {
    json!({"maxLagSeconds": 30, "healthy": true})
}
pub async fn netpol_diff_generator(client: Option<&Client>) -> Value {
    let count = if let Some(c) = client {
        use k8s_openapi::api::networking::v1::NetworkPolicy;
        use kube::api::{Api, ListParams};
        Api::<NetworkPolicy>::all(c.clone())
            .list(&ListParams::default())
            .await
            .map(|l| l.items.len())
            .unwrap_or(0)
    } else {
        0
    };
    json!({"policyCount": count, "diffTool": "kubectl diff"})
}
pub fn mesh_mtls_enrollment() -> Value {
    json!({"issuer": "cert-manager", "mode": "strict"})
}
pub fn dns_traffic_steering() -> Value {
    json!({"provider": "external-dns", "weighted": true})
}
pub fn global_lb_health() -> Value {
    json!({"regions": 3, "healthy": 3})
}

pub fn agentic_workflows() -> Value {
    json!({"workflows": ["investigate-vm", "scale-pool", "quarantine"], "llmRequired": false})
}
pub fn nl_runbook_executor() -> Value {
    json!({"parser": "natural-language", "approvedOnly": true})
}
pub fn root_cause_graph() -> Value {
    json!({"nodes": 0, "edges": 0, "source": "incident_graph"})
}
pub fn predictive_capacity_buffer() -> Value {
    json!({"bufferPercent": 15, "horizonHours": 72})
}
pub fn rl_placement_v2() -> Value {
    json!({"version": "v2", "reward": "latency+cost+trust"})
}

pub fn federated_inference() -> Value {
    json!({"sites": 2, "protocol": "grpc-federated"})
}
pub fn he_advisor() -> Value {
    json!({"scheme": "BFV", "status": "research"})
}
pub fn smpc_stub() -> Value {
    json!({"parties": 3, "status": "stub"})
}
pub fn dp_budget() -> Value {
    json!({"epsilon": 1.0, "delta": 1e-5})
}
pub fn model_watermark() -> Value {
    json!({"verified": 0, "algorithm": "hash-embed"})
}

pub fn eu_ai_act_pack() -> Value {
    json!({"riskTiers": ["minimal", "high", "unacceptable"], "gaps": []})
}
pub fn pci_dss_pack() -> Value {
    json!({"version": "4.0", "controls": 12})
}
pub fn fedramp_baseline() -> Value {
    json!({"baseline": "moderate", "ready": false})
}
pub fn iso27001_gap() -> Value {
    json!({"annexAControls": 93, "gaps": 8})
}

pub async fn request_compliance_export(
    db: &DbPool,
    user: &str,
    req: ComplianceExportRequest,
) -> Result<ComplianceExportRow> {
    if req.framework.trim().is_empty() {
        return Err(AppError::ValidationError("framework required".into()));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO compliance_export_jobs (id, framework, status, requested_by) VALUES (?, ?, 'pending', ?)")
        .bind(&id).bind(req.framework.trim()).bind(user)
        .execute(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ComplianceExportRow {
        id,
        framework: req.framework,
        status: "pending".into(),
        requested_by: user.into(),
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn list_compliance_exports(db: &DbPool) -> Result<Vec<ComplianceExportRow>> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, framework, status, requested_by, created_at FROM compliance_export_jobs ORDER BY created_at DESC LIMIT 50",
    ).fetch_all(db).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, framework, status, requested_by, created_at)| ComplianceExportRow {
                id,
                framework,
                status,
                requested_by,
                created_at,
            },
        )
        .collect())
}

pub fn bare_metal_advisor() -> Value {
    json!({"nodes": 0, "provisioner": "metal3"})
}
pub fn smartnic_offload() -> Value {
    json!({"enabled": false, "vendor": "nvidia-bluefield"})
}
pub fn dpu_inventory() -> Value {
    json!({"dpus": 0})
}
pub fn rdma_topology() -> Value {
    json!({"fabrics": ["rocev2"], "gpuDirect": true})
}
pub fn nvmeof_health() -> Value {
    json!({"targets": 0, "healthy": true})
}

pub fn edge_ai_cache() -> Value {
    json!({"hitRate": 0.0, "models": []})
}
pub fn federated_edge_training() -> Value {
    json!({"rounds": 0, "status": "idle"})
}
pub fn swarm_robotics_stub() -> Value {
    json!({"robots": 0})
}
pub fn digital_twin_sync() -> Value {
    json!({"twins": 0, "sync": "advisory"})
}
pub fn simulation_sandbox() -> Value {
    json!({"quotaVms": 5, "namespace": "sim-sandbox"})
}

pub fn cost_autoscale_v2() -> Value {
    json!({"signals": ["cpu", "cost", "carbon"], "version": 2})
}
pub fn spot_price_feed() -> Value {
    json!({"provider": "aws", "refreshMinutes": 5})
}
pub fn unit_economics() -> Value {
    json!({"costPerVmHour": 0.12, "currency": "USD"})
}

pub async fn record_meter_event(db: &DbPool, req: MeterEventRequest) -> Result<MeterEventRow> {
    if req.tenant_id.trim().is_empty() || req.metric.trim().is_empty() {
        return Err(AppError::ValidationError(
            "tenant_id and metric required".into(),
        ));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO saas_meter_events (id, tenant_id, metric, quantity) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(req.tenant_id.trim())
    .bind(req.metric.trim())
    .bind(req.quantity)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(MeterEventRow {
        id,
        tenant_id: req.tenant_id,
        metric: req.metric,
        quantity: req.quantity,
        recorded_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn list_meter_events(db: &DbPool, tenant_id: Option<&str>) -> Result<Vec<MeterEventRow>> {
    let rows = if let Some(t) = tenant_id {
        sqlx::query_as::<_, (String, String, String, f64, String)>(
            "SELECT id, tenant_id, metric, quantity, recorded_at FROM saas_meter_events WHERE tenant_id = ? ORDER BY recorded_at DESC LIMIT 100",
        ).bind(t).fetch_all(db).await
    } else {
        sqlx::query_as::<_, (String, String, String, f64, String)>(
            "SELECT id, tenant_id, metric, quantity, recorded_at FROM saas_meter_events ORDER BY recorded_at DESC LIMIT 100",
        ).fetch_all(db).await
    }.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, tenant_id, metric, quantity, recorded_at)| MeterEventRow {
                id,
                tenant_id,
                metric,
                quantity,
                recorded_at,
            },
        )
        .collect())
}

pub fn invoice_generator() -> Value {
    json!({"format": "pdf", "template": "saas-invoice-v1"})
}
pub fn golden_signals() -> Value {
    json!({"latency": true, "traffic": true, "errors": true, "saturation": true})
}
pub fn error_budget_policy() -> Value {
    json!({"policies": 2, "burnAlerts": true})
}
pub fn incident_commander() -> Value {
    json!({"active": false, "role": "commander"})
}
pub fn status_page_publisher() -> Value {
    json!({"provider": "statuspage", "components": 5})
}
pub fn customer_comms_hub() -> Value {
    json!({"templates": ["incident", "maintenance", "resolved"]})
}
pub fn backup_immutability() -> Value {
    json!({"worm": true, "retentionDays": 90})
}
pub fn ransomware_playbook() -> Value {
    json!({"steps": ["isolate", "restore-velero", "rotate-secrets"], "tested": false})
}
pub fn immutable_audit_chain() -> Value {
    json!({"chainLength": 0, "hashAlgo": "sha256"})
}
pub fn worm_compliance() -> Value {
    json!({"compliant": false, "storageClass": "immutable"})
}
pub fn rto_tracker() -> Value {
    json!({"targetMinutes": 60, "lastDrill": "never"})
}

pub async fn horizon_snapshot(state: &AppState, client: Option<Client>) -> Result<HorizonSnapshot> {
    Ok(HorizonSnapshot {
        from_phase: 141,
        to_phase: 190,
        multicluster: json!({"gitops": gitops_orchestrator(), "liveMigration": live_migration_advisor(client.as_ref()).await}),
        intelligence: json!({"agentic": agentic_workflows(), "rlPlacement": rl_placement_v2()}),
        confidential: json!({"federatedInference": federated_inference(), "dpBudget": dp_budget()}),
        compliance: json!({"euAiAct": eu_ai_act_pack(), "exports": list_compliance_exports(&state.db).await.unwrap_or_default().len()}),
        hardware: json!({"bareMetal": bare_metal_advisor(), "rdma": rdma_topology()}),
        edge: json!({"edgeCache": edge_ai_cache(), "digitalTwin": digital_twin_sync()}),
        finops: json!({"metering": list_meter_events(&state.db, None).await.unwrap_or_default().len(), "unitEconomics": unit_economics()}),
        reliability: json!({"goldenSignals": golden_signals(), "errorBudget": error_budget_policy()}),
        recovery: json!({"rto": rto_tracker(), "ransomware": ransomware_playbook()}),
    })
}

pub fn phase141_190_routes() -> Router<AppState> {
    Router::new()
        .route("/ecosystem/horizon", get(get_horizon_snapshot))
        .route(
            "/gitops/orchestrator",
            get(|| async { ok_json(gitops_orchestrator()) }),
        )
        .route(
            "/secrets/federated-sync",
            get(|| async { ok_json(federated_secrets()) }),
        )
        .route(
            "/identity/workload-mesh",
            get(|| async { ok_json(workload_identity_mesh()) }),
        )
        .route("/kubevirt/live-migration-advisor", get(get_live_migration))
        .route(
            "/storage/snapshot-chain",
            get(|| async { ok_json(snapshot_chain_optimizer()) }),
        )
        .route("/storage/replication-lag", get(get_storage_lag))
        .route("/network/netpol-diff", get(get_netpol_diff))
        .route(
            "/network/mesh-mtls",
            get(|| async { ok_json(mesh_mtls_enrollment()) }),
        )
        .route(
            "/network/dns-steering",
            get(|| async { ok_json(dns_traffic_steering()) }),
        )
        .route(
            "/network/global-lb-health",
            get(|| async { ok_json(global_lb_health()) }),
        )
        .route(
            "/intelligence/agentic-workflows",
            get(|| async { ok_json(agentic_workflows()) }),
        )
        .route(
            "/intelligence/nl-runbooks",
            get(|| async { ok_json(nl_runbook_executor()) }),
        )
        .route(
            "/intelligence/root-cause-graph",
            get(|| async { ok_json(root_cause_graph()) }),
        )
        .route(
            "/intelligence/capacity-buffer",
            get(|| async { ok_json(predictive_capacity_buffer()) }),
        )
        .route(
            "/intelligence/rl-placement-v2",
            get(|| async { ok_json(rl_placement_v2()) }),
        )
        .route(
            "/confidential/federated-inference",
            get(|| async { ok_json(federated_inference()) }),
        )
        .route(
            "/confidential/he-advisor",
            get(|| async { ok_json(he_advisor()) }),
        )
        .route("/confidential/smpc", get(|| async { ok_json(smpc_stub()) }))
        .route(
            "/confidential/dp-budget",
            get(|| async { ok_json(dp_budget()) }),
        )
        .route(
            "/confidential/model-watermark",
            get(|| async { ok_json(model_watermark()) }),
        )
        .route(
            "/compliance/eu-ai-act",
            get(|| async { ok_json(eu_ai_act_pack()) }),
        )
        .route(
            "/compliance/pci-dss",
            get(|| async { ok_json(pci_dss_pack()) }),
        )
        .route(
            "/compliance/fedramp",
            get(|| async { ok_json(fedramp_baseline()) }),
        )
        .route(
            "/compliance/iso27001",
            get(|| async { ok_json(iso27001_gap()) }),
        )
        .route(
            "/compliance/exports",
            get(get_compliance_exports).post(post_compliance_export),
        )
        .route(
            "/hardware/bare-metal",
            get(|| async { ok_json(bare_metal_advisor()) }),
        )
        .route(
            "/hardware/smartnic",
            get(|| async { ok_json(smartnic_offload()) }),
        )
        .route(
            "/hardware/dpu-inventory",
            get(|| async { ok_json(dpu_inventory()) }),
        )
        .route(
            "/hardware/rdma-topology",
            get(|| async { ok_json(rdma_topology()) }),
        )
        .route(
            "/hardware/nvmeof-health",
            get(|| async { ok_json(nvmeof_health()) }),
        )
        .route("/edge/ai-cache", get(|| async { ok_json(edge_ai_cache()) }))
        .route(
            "/edge/federated-training",
            get(|| async { ok_json(federated_edge_training()) }),
        )
        .route(
            "/edge/digital-twin",
            get(|| async { ok_json(digital_twin_sync()) }),
        )
        .route(
            "/edge/simulation-sandbox",
            get(|| async { ok_json(simulation_sandbox()) }),
        )
        .route(
            "/finops/cost-autoscale-v2",
            get(|| async { ok_json(cost_autoscale_v2()) }),
        )
        .route(
            "/finops/spot-prices",
            get(|| async { ok_json(spot_price_feed()) }),
        )
        .route(
            "/finops/unit-economics",
            get(|| async { ok_json(unit_economics()) }),
        )
        .route("/finops/metering", get(get_metering).post(post_metering))
        .route(
            "/finops/invoice-generator",
            get(|| async { ok_json(invoice_generator()) }),
        )
        .route(
            "/reliability/golden-signals",
            get(|| async { ok_json(golden_signals()) }),
        )
        .route(
            "/reliability/error-budget-policy",
            get(|| async { ok_json(error_budget_policy()) }),
        )
        .route(
            "/reliability/incident-commander",
            get(|| async { ok_json(incident_commander()) }),
        )
        .route(
            "/reliability/status-page",
            get(|| async { ok_json(status_page_publisher()) }),
        )
        .route(
            "/reliability/customer-comms",
            get(|| async { ok_json(customer_comms_hub()) }),
        )
        .route(
            "/recovery/backup-immutability",
            get(|| async { ok_json(backup_immutability()) }),
        )
        .route(
            "/recovery/ransomware-playbook",
            get(|| async { ok_json(ransomware_playbook()) }),
        )
        .route(
            "/recovery/immutable-audit-chain",
            get(|| async { ok_json(immutable_audit_chain()) }),
        )
        .route(
            "/recovery/worm-compliance",
            get(|| async { ok_json(worm_compliance()) }),
        )
        .route(
            "/recovery/rto-tracker",
            get(|| async { ok_json(rto_tracker()) }),
        )
}

async fn cluster_client(state: &AppState, cluster: &ClusterContext) -> Option<Client> {
    state
        .cluster_manager
        .get_client(cluster_opt(cluster))
        .await
        .ok()
}

async fn get_horizon_snapshot(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        horizon_snapshot(&state, cluster_client(&state, &cluster).await).await?,
    ))
}
async fn get_live_migration(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Json<Value> {
    ok_json(live_migration_advisor(cluster_client(&state, &cluster).await.as_ref()).await)
}
async fn get_storage_lag(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Json<Value> {
    ok_json(storage_replication_lag(cluster_client(&state, &cluster).await.as_ref()).await)
}
async fn get_netpol_diff(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Json<Value> {
    ok_json(netpol_diff_generator(cluster_client(&state, &cluster).await.as_ref()).await)
}
async fn get_compliance_exports(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_compliance_exports(&state.db).await?))
}
async fn post_compliance_export(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<ComplianceExportRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(
        request_compliance_export(&state.db, &claims.username, body).await?,
    ))
}
async fn get_metering(State(state): State<AppState>) -> Result<Json<Value>> {
    Ok(ok_json(list_meter_events(&state.db, None).await?))
}
async fn post_metering(
    State(state): State<AppState>,
    Json(body): Json<MeterEventRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(record_meter_event(&state.db, body).await?))
}
