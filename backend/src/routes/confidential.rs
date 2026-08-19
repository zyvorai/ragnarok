// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Confidential computing API (attestation, trust, images, sovereign).

use axum::{
    extract::{Path, Query, State},
    response::Json,
    Extension,
};
use serde::Deserialize;
use serde_json::json;

use crate::confidential::{
    attestation::{AttestationReport, AttestationService},
    guestkit::{inspect, GuestKitRequest, InspectionMode},
    image::ImageCatalog,
    secrets::{BrokerRequest, SecretBroker, SecretBrokerProvider},
    tee::probe_host_tee,
    trust::fleet_trust_scores,
};
use crate::error::AppError;
use crate::kube::virt;
use crate::middleware::cluster::ClusterContext;
use crate::routes::{cluster_opt, parse_vm_id_for_claims};
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: serde::Serialize>(data: T) -> Json<serde_json::Value> {
    Json(json!({ "success": true, "data": data }))
}

/// GET /confidential/capabilities
pub async fn get_capabilities(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let host = probe_host_tee();
    let mut clusters = Vec::new();
    if let Ok(client) = state.cluster_manager.get_client(cluster_opt(&ctx)).await {
        let cluster_name = cluster_opt(&ctx).unwrap_or("default").to_string();
        if let Ok(inv) =
            crate::confidential::cluster_tee::inventory_cluster(client, &cluster_name).await
        {
            clusters = inv;
        }
    }
    let caps = crate::confidential::tee::capabilities_with_inventory(host, clusters);
    let caps_value = serde_json::to_value(&caps).unwrap_or(json!({}));
    let mode = match crate::confidential::quote_verify::attestation_mode() {
        crate::confidential::quote_verify::AttestationMode::Strict => "strict",
        crate::confidential::quote_verify::AttestationMode::PolicyOnly => "policy-only",
        crate::confidential::quote_verify::AttestationMode::Simulated => "simulated",
    };
    let enriched = serde_json::json!({
        "host": caps_value.get("host"),
        "clusters": caps_value.get("clusters"),
        "supportedRuntimeClasses": caps_value.get("supportedRuntimeClasses"),
        "attestationMode": mode,
        "quoteTools": crate::confidential::quote_verify::quote_tool_status(),
        "schedulerWebhook": scheduler_webhook_status(),
    });
    Ok(ok_json(enriched))
}

pub(crate) fn scheduler_webhook_status() -> serde_json::Value {
    let enforced = std::env::var("RAGNAROK_SCHEDULER_WEBHOOK_ENFORCED")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let tls = std::env::var("RAGNAROK_WEBHOOK_TLS_CERT")
        .ok()
        .filter(|p| std::path::Path::new(p).exists())
        .is_some();
    json!({
        "tlsListener": tls,
        "enforcementHint": enforced,
        "namespaceLabel": "ragnarok.zyvor.dev/confidential-enforcement=true"
    })
}

/// POST /confidential/attestation/verify
pub async fn post_attestation_verify(
    Json(report): Json<AttestationReport>,
) -> Result<Json<serde_json::Value>, AppError> {
    use crate::confidential::attestation::AttestationVerdict;
    use std::sync::Arc;

    let svc = AttestationService::new(crate::confidential::data_dir());
    let resp = svc
        .verify(&report)
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let broker = SecretBroker::new(
        Arc::new(AttestationService::new(crate::confidential::data_dir())),
        &crate::confidential::data_dir(),
    );
    match resp.verdict {
        AttestationVerdict::Pass => {
            let _ = broker
                .release_all_pending(&report.vm_id, SecretBrokerProvider::Vault)
                .await;
        }
        AttestationVerdict::Fail => {
            broker.on_attestation_failure(&report.vm_id, AttestationVerdict::Fail);
            crate::confidential::trust_enforcement::enforce_on_attestation_failure(&report.vm_id);
        }
        AttestationVerdict::Pending => {}
    }

    Ok(ok_json(resp))
}

/// GET /confidential/attestation/{vm_id}/status
pub async fn get_attestation_status(
    Path(vm_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let svc = AttestationService::new(crate::confidential::data_dir());
    svc.status(&vm_id)
        .map(ok_json)
        .ok_or_else(|| AppError::NotFound(format!("no attestation record for {vm_id}")))
}

/// GET /confidential/attestation/{vm_id}/explain
pub async fn get_attestation_explain(
    Path(vm_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let svc = AttestationService::new(crate::confidential::data_dir());
    Ok(ok_json(
        svc.explain(&vm_id)
            .map_err(|e| AppError::NotFound(e.to_string()))?,
    ))
}

/// GET /confidential/trust-score/{id}
pub async fn get_trust_score(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(ctx): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let vm = virt::get_vm(client, &namespace, &name).await?;
    let conf =
        crate::confidential::kubevirt::confidential_from_labels(&vm.metadata).unwrap_or_default();
    let svc = AttestationService::new(crate::confidential::data_dir());
    Ok(ok_json(crate::confidential::network::compute_trust_score(
        &name,
        svc.passed(&name),
        if conf.enabled { 1 } else { 0 },
        conf.isolation.debug_allowed,
        conf.image_digest.as_deref(),
    )))
}

/// GET /confidential/trust-scores
pub async fn get_trust_scores_fleet(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let vms = virt::list_vms(client, &state.config.default_namespace).await?;
    let svc = AttestationService::new(crate::confidential::data_dir());
    let mut pairs = Vec::new();
    for kube_vm in vms {
        if let Some(name) = kube_vm.metadata.name.clone() {
            if let Some(conf) =
                crate::confidential::kubevirt::confidential_from_labels(&kube_vm.metadata)
            {
                pairs.push((name, conf));
            }
        }
    }
    let refs: Vec<(&str, &crate::confidential::ConfidentialVmSpec)> =
        pairs.iter().map(|(n, c)| (n.as_str(), c)).collect();
    Ok(ok_json(fleet_trust_scores(&refs, &svc)))
}

#[derive(Deserialize)]
pub struct SecretReleaseBody {
    pub vm_id: String,
    pub secret_name: String,
    #[serde(default = "default_provider")]
    pub provider: String,
}

fn default_provider() -> String {
    "vault".into()
}

/// POST /confidential/secrets/release
pub async fn post_secret_release(
    Json(body): Json<SecretReleaseBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    use std::sync::Arc;

    let att = Arc::new(AttestationService::new(crate::confidential::data_dir()));
    let broker = SecretBroker::new(att, &crate::confidential::data_dir());
    let provider = match body.provider.as_str() {
        "kbs" => SecretBrokerProvider::Kbs,
        "aws-kms" => SecretBrokerProvider::AwsKms,
        "azure-kv" => SecretBrokerProvider::AzureKv,
        _ => SecretBrokerProvider::Vault,
    };
    Ok(ok_json(
        broker
            .request_release(&BrokerRequest {
                vm_id: body.vm_id,
                secret_name: body.secret_name,
                provider,
            })
            .await
            .map_err(|e| AppError::Forbidden(e.to_string()))?,
    ))
}

/// GET /confidential/secrets/{vm_id}/status
pub async fn get_secret_status(Path(vm_id): Path<String>) -> Json<serde_json::Value> {
    use std::sync::Arc;

    let att = Arc::new(AttestationService::new(crate::confidential::data_dir()));
    let broker = SecretBroker::new(att, &crate::confidential::data_dir());
    ok_json(broker.status_for_vm(&vm_id))
}

/// GET /confidential/images
pub async fn get_image_catalog() -> Json<serde_json::Value> {
    let catalog = ImageCatalog::load(&crate::confidential::data_dir());
    ok_json(catalog.list())
}

/// GET /confidential/sovereign/status
pub async fn get_sovereign_status() -> Json<serde_json::Value> {
    ok_json(crate::confidential::sovereign::sovereign_status())
}

/// GET /confidential/composite/status — composite Ragnarok + Aether deployment facts (no secrets).
pub async fn get_composite_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok_json(crate::confidential::aether_client::composite_status(&state.config).await)
}

#[derive(Deserialize)]
pub struct GuestKitBody {
    pub vm_id: String,
    pub image_path: Option<String>,
    #[serde(default = "default_gk_mode")]
    pub mode: String,
}

fn default_gk_mode() -> String {
    "pre-launch".into()
}

#[derive(Deserialize)]
pub struct ImageSignBody {
    pub name: String,
    pub path: String,
    #[serde(default = "default_signing_key")]
    pub signing_key_id: String,
}

fn default_signing_key() -> String {
    "cosign://ragnarok".into()
}

/// POST /confidential/images/sign
pub async fn post_image_sign(
    Json(body): Json<ImageSignBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let path = std::path::Path::new(&body.path);
    let catalog = ImageCatalog::load(&crate::confidential::data_dir());
    let manifest = catalog
        .sign(&body.name, path, &body.signing_key_id)
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    Ok(ok_json(manifest))
}

/// POST /confidential/preflight
pub async fn post_preflight(
    Json(body): Json<crate::confidential::preflight::PreflightRequest>,
) -> Json<serde_json::Value> {
    ok_json(crate::confidential::preflight::run_preflight(&body))
}

/// POST /confidential/trust/evaluate — AI trust engine (advisory or enforced)
pub async fn post_trust_evaluate(
    Json(body): Json<crate::confidential::trust_evaluate::TrustEvaluateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if crate::confidential::trust_enforcement::enforcement_enabled() {
        let result = crate::confidential::trust_enforcement::enforce_trust(&body, false)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        return Ok(ok_json(result));
    }
    Ok(ok_json(
        crate::confidential::trust_evaluate::evaluate_trust(&body),
    ))
}

/// POST /confidential/trust/enforce — always apply quarantine/revoke when policy triggers
pub async fn post_trust_enforce(
    Json(body): Json<crate::confidential::trust_evaluate::TrustEvaluateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = crate::confidential::trust_enforcement::enforce_trust(&body, true)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(result))
}

/// GET /confidential/spire/status
pub async fn get_spire_status() -> Json<serde_json::Value> {
    ok_json(crate::confidential::spire::status())
}

/// GET /confidential/trust/quarantine
pub async fn get_quarantine_list() -> Json<serde_json::Value> {
    let store = crate::confidential::trust_enforcement::QuarantineStore::load(
        &crate::confidential::data_dir(),
    );
    ok_json(store.list())
}

/// GET /confidential/runtime-pools
pub async fn get_runtime_pools(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let pools = crate::confidential::runtime_pool::list_runtime_pools(client).await;
    Ok(ok_json(pools))
}

/// POST /confidential/runtime-pools
pub async fn post_runtime_pool(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Json(spec): Json<crate::confidential::runtime_pool::RuntimePoolSpec>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    crate::confidential::runtime_pool::create_runtime_pool_crd(&client, spec.clone())
        .await
        .map_err(AppError::ValidationError)?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "runtime_pool.created",
        &claims.username,
        "runtime_pool",
        &spec.name,
        &spec.display_name,
    )
    .await;
    Ok((
        axum::http::StatusCode::CREATED,
        ok_json(json!({ "created": true })),
    ))
}

/// DELETE /confidential/runtime-pools/{name}
pub async fn delete_runtime_pool(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
) -> Result<axum::http::StatusCode, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    crate::confidential::runtime_pool::delete_runtime_pool_crd(&client, &name)
        .await
        .map_err(AppError::ValidationError)?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "runtime_pool.deleted",
        &claims.username,
        "runtime_pool",
        &name,
        "",
    )
    .await;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// GET /confidential/firmware-inventory
pub async fn get_firmware_inventory(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let inv = crate::confidential::firmware_inventory::collect_firmware_inventory(client)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(ok_json(inv))
}

/// POST /confidential/kata/workloads
pub async fn post_kata_workload(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<crate::confidential::kata_workload::KataWorkloadRequest>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let domains = crate::confidential::governance::list_trust_domains(&state.db).await?;
    crate::confidential::governance::validate_pool_for_namespace(
        &domains,
        &body.namespace,
        &body.runtime_pool_ref,
    )
    .map_err(AppError::Forbidden)?;
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let resp = crate::confidential::kata_workload::create_kata_workload(client, body.clone())
        .await
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "kata_workload.created",
        &claims.username,
        "pod",
        &resp.name,
        &format!("pool={} ns={}", resp.pool, resp.namespace),
    )
    .await;
    Ok((axum::http::StatusCode::CREATED, ok_json(resp)))
}

/// GET /confidential/kata/catalog
pub async fn get_kata_catalog() -> Json<serde_json::Value> {
    ok_json(crate::confidential::kata_catalog::build_catalog())
}

/// GET /confidential/kata/templates
pub async fn get_kata_templates() -> Json<serde_json::Value> {
    ok_json(crate::confidential::kata_catalog::build_templates())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataInitDataBody {
    pub policy: String,
    #[serde(default)]
    pub workload_name: Option<String>,
    #[serde(default)]
    pub hypervisor_vcpus: Option<u32>,
    #[serde(default)]
    pub hypervisor_memory_mb: Option<u32>,
}

/// POST /confidential/kata/init-data/validate
pub async fn post_kata_init_data_validate(
    Json(body): Json<KataInitDataBody>,
) -> Json<serde_json::Value> {
    let req = crate::confidential::kata_init_data::KataInitDataRequest {
        policy: body.policy,
        workload_name: body.workload_name,
        hypervisor_vcpus: body.hypervisor_vcpus,
        hypervisor_memory_mb: body.hypervisor_memory_mb,
    };
    ok_json(crate::confidential::kata_init_data::validate_init_data(
        &req,
    ))
}

/// POST /confidential/kata/init-data/generate
pub async fn post_kata_init_data_generate(
    Json(body): Json<KataInitDataBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let req = crate::confidential::kata_init_data::KataInitDataRequest {
        policy: body.policy,
        workload_name: body.workload_name,
        hypervisor_vcpus: body.hypervisor_vcpus,
        hypervisor_memory_mb: body.hypervisor_memory_mb,
    };
    let result = crate::confidential::kata_init_data::generate_init_data(&req)
        .map_err(AppError::ValidationError)?;
    Ok(ok_json(result))
}

/// GET /confidential/kata/inventory
pub async fn get_kata_inventory(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let inv = crate::confidential::kata_inventory::inventory(client.as_ref()).await;
    Ok(ok_json(inv))
}

/// GET /confidential/kata/preflight
pub async fn get_kata_preflight(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let pf = crate::confidential::kata_inventory::preflight(client.as_ref()).await;
    Ok(ok_json(pf))
}

/// GET /confidential/kata/workloads
pub async fn list_kata_workloads(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let inv = crate::confidential::kata_inventory::inventory(client.as_ref()).await;
    Ok(ok_json(inv.kata_pods))
}

/// DELETE /confidential/kata/workloads/{namespace}/{name}
pub async fn delete_kata_workload(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    axum::extract::Path((namespace, name)): axum::extract::Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    crate::confidential::kata_workload::delete_kata_workload(client, &namespace, &name)
        .await
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    let _ = crate::confidential::governance::append_audit(
        &state.db,
        "kata_workload.deleted",
        &claims.username,
        "pod",
        &name,
        &format!("ns={namespace}"),
    )
    .await;
    Ok(ok_json(
        serde_json::json!({ "deleted": true, "namespace": namespace, "name": name }),
    ))
}

/// GET /confidential/gpu-quota-usage
pub async fn get_gpu_quota_usage(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Query(q): Query<GpuQuotaQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state.cluster_manager.get_client(cluster_opt(&ctx)).await?;
    let pods: kube::Api<k8s_openapi::api::core::v1::Pod> = kube::Api::all(client);
    let list = pods
        .list(&kube::api::ListParams::default())
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let namespace = q
        .namespace
        .unwrap_or_else(|| state.config.default_namespace.clone());
    let mut gpu_workloads = 0u32;
    for p in list.items {
        let ns = p.metadata.namespace.as_deref().unwrap_or_default();
        if ns != namespace {
            continue;
        }
        let labels = p.metadata.labels.unwrap_or_default();
        if labels
            .get("ragnarok.zyvor.dev/runtime-pool")
            .map(|n| n.contains("gpu"))
            .unwrap_or(false)
        {
            gpu_workloads += 1;
        }
    }
    let quota = crate::middleware::quota::fetch_namespace_quota(&state.db, &namespace).await?;
    Ok(ok_json(json!({
        "namespace": namespace,
        "gpuPoolWorkloads": gpu_workloads,
        "maxGpuConfidentialPods": quota.as_ref().and_then(|q| q.max_gpu_confidential_pods),
        "maxSnpVms": quota.as_ref().and_then(|q| q.max_snp_vms),
        "maxConfidentialVcpu": quota.as_ref().and_then(|q| q.max_confidential_vcpu),
        "atLimit": quota.as_ref().and_then(|q| q.max_gpu_confidential_pods).map(|max| gpu_workloads as i64 >= max).unwrap_or(false),
        "hint": "Counts pods with runtime-pool containing gpu in the target namespace"
    })))
}

#[derive(Deserialize)]
pub struct GpuQuotaQuery {
    pub namespace: Option<String>,
}

/// GET /confidential/security-profiles
pub async fn get_security_profiles() -> Json<serde_json::Value> {
    ok_json(crate::confidential::security_profile::builtin_profiles())
}

/// POST /confidential/security-profiles/resolve
pub async fn post_resolve_security_profile(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Json(body): Json<ResolveProfileBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let pools = crate::confidential::runtime_pool::list_runtime_pools(client).await;
    let pool = if let Some(ref r) = body.runtime_pool_ref {
        crate::confidential::runtime_pool::find_pool(&pools, r)
            .ok_or_else(|| AppError::ValidationError(format!("Unknown runtime pool '{r}'")))?
    } else {
        let p = body
            .security_profile
            .as_deref()
            .unwrap_or("standard-confidential");
        crate::confidential::runtime_pool::pool_for_profile(&pools, p)
            .ok_or_else(|| AppError::ValidationError(format!("No pool for profile '{p}'")))?
    };
    let profile = body
        .security_profile
        .as_deref()
        .or_else(|| pool.security_profiles.first().map(|s| s.as_str()))
        .unwrap_or("standard-confidential");
    let resolved = crate::confidential::security_profile::resolve_profile(profile, pool)
        .ok_or_else(|| AppError::ValidationError(format!("Unknown profile '{profile}'")))?;
    Ok(ok_json(resolved))
}

#[derive(Deserialize)]
pub struct ResolveProfileBody {
    pub security_profile: Option<String>,
    pub runtime_pool_ref: Option<String>,
}

/// POST /confidential/scheduler/admit-webhook — Kubernetes ValidatingWebhook (AdmissionReview)
pub async fn post_scheduler_admit_webhook(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let domains = crate::confidential::governance::list_trust_domains(&state.db).await?;
    let resp = crate::confidential::scheduler_admission::handle_k8s_admission_review(
        client,
        body,
        Some(&domains),
    )
    .await?;
    Ok(Json(resp))
}

/// POST /confidential/scheduler/admit — placement enforcement webhook helper
pub async fn post_scheduler_admit(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Json(body): Json<crate::confidential::scheduler_admission::SchedulerAdmitRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let domains = crate::confidential::governance::list_trust_domains(&state.db).await?;
    let resp =
        crate::confidential::scheduler_admission::evaluate_admission(client, &body, Some(&domains))
            .await?;
    Ok(ok_json(resp))
}

/// GET /confidential/fabric/readiness
pub async fn get_fabric_readiness(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let composite = crate::confidential::aether_client::composite_status(&state.config).await;
    let spire = crate::confidential::spire::status();
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let pools = crate::confidential::runtime_pool::list_runtime_pools(client.clone()).await;
    let ready = pools.iter().filter(|p| p.status.phase == "Ready").count();
    let probes = crate::confidential::fabric_probes::probe_cluster(client.as_ref()).await;
    Ok(ok_json(
        crate::confidential::apply_profile::fabric_readiness(
            composite.aether_reachable,
            spire.enabled,
            spire.agent_reachable,
            pools.len(),
            ready,
            &probes,
        ),
    ))
}

/// GET /confidential/hub/bundle — everything the Confidential Hub page and its cards
/// need in one response, replacing ~24 independent round trips (page-level Promise.all
/// plus each card's own mount-time fetch) with one in-process fan-out. Every individual
/// route this folds together is left in place for manual refresh actions.
///
/// Mounted under `read_routes` (any authenticated user), unlike GET /governance/
/// trust-domains and GET /governance/confidential-audit, which are admin_routes-only.
/// Since this handler calls those same service functions directly rather than going
/// through their route's `require_admin` layer, it must re-check the role itself --
/// trust_domains/confidential_audit come back empty for non-admin callers.
pub async fn get_confidential_hub_bundle(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let cluster_name = cluster_opt(&ctx).unwrap_or("default").to_string();
    let is_admin = claims.role.eq_ignore_ascii_case("admin");
    let bundle = crate::confidential::hub_bundle::build_hub_bundle(
        &state.db,
        client,
        &state.config,
        &cluster_name,
        &state.config.default_namespace,
        is_admin,
    )
    .await?;
    Ok(ok_json(bundle))
}

/// GET /confidential/platform/summary
pub async fn get_platform_summary(
    State(state): State<AppState>,
    Extension(ctx): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&ctx))
        .await
        .ok();
    let composite = crate::confidential::aether_client::composite_status(&state.config).await;
    let summary = crate::confidential::platform_summary::build_platform_summary(
        &state.db,
        client,
        composite.aether_reachable,
    )
    .await?;
    Ok(ok_json(summary))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustPolicyValidateBody {
    /// Policy JSON string or object; defaults to `RAGNAROK_TRUST_POLICY` when omitted.
    #[serde(default)]
    pub policy: Option<serde_json::Value>,
    /// Sample VM spec to evaluate against; defaults to confidential-enabled SEV-SNP stub.
    #[serde(default)]
    pub vm_spec: Option<crate::confidential::models::ConfidentialVmSpec>,
}

/// POST /confidential/trust-policy/validate
pub async fn post_trust_policy_validate(
    Json(body): Json<TrustPolicyValidateBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    use crate::confidential::models::ConfidentialVmSpec;
    use crate::confidential::policy::TrustPolicy;
    use crate::confidential::tee::{capabilities_with_inventory, probe_host_tee};

    let host_status = probe_host_tee();
    let caps = capabilities_with_inventory(host_status, vec![]);
    let mut conf = body.vm_spec.unwrap_or_else(|| ConfidentialVmSpec {
        enabled: true,
        ..Default::default()
    });
    if conf.enabled && !conf.attestation.required {
        conf.attestation.required = true;
    }

    let raw = match body.policy {
        Some(v) if v.is_string() => v.as_str().unwrap_or("").to_string(),
        Some(v) => serde_json::to_string(&v).unwrap_or_default(),
        None => std::env::var("RAGNAROK_TRUST_POLICY").unwrap_or_default(),
    };

    let result = TrustPolicy::validate_json(&raw, &conf, &caps);
    Ok(ok_json(result))
}

/// POST /confidential/guestkit/inspect
pub async fn post_guestkit_inspect(Json(body): Json<GuestKitBody>) -> Json<serde_json::Value> {
    let mode = match body.mode.as_str() {
        "offline-policy" => InspectionMode::OfflinePolicy,
        "post-shutdown" => InspectionMode::PostShutdown,
        "attested-repair" => InspectionMode::AttestedRepair,
        _ => InspectionMode::PreLaunch,
    };
    ok_json(inspect(&GuestKitRequest {
        vm_id: body.vm_id,
        image_path: body.image_path,
        mode,
        policy_manifest: None,
    }))
}
