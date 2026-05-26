//! Confidential computing API (attestation, trust, images, sovereign).

use axum::{
    extract::{Path, State},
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
    sovereign::SovereignConfig,
    tee::{probe_host_tee, TeeCapabilities},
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
    State(_state): State<AppState>,
    Extension(_ctx): Extension<ClusterContext>,
) -> Json<serde_json::Value> {
    let caps = TeeCapabilities {
        host: probe_host_tee(),
        clusters: vec![],
    };
    ok_json(caps)
}

/// POST /confidential/attestation/verify
pub async fn post_attestation_verify(
    Json(report): Json<AttestationReport>,
) -> Result<Json<serde_json::Value>, AppError> {
    let svc = AttestationService::new(crate::confidential::data_dir());
    let resp = svc
        .verify(&report)
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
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
    let conf = crate::confidential::kubevirt::confidential_from_labels(&vm.metadata)
        .unwrap_or_default();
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
    let att = std::sync::Arc::new(AttestationService::new(crate::confidential::data_dir()));
    let broker = SecretBroker::new(att);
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
            .map_err(|e| AppError::Forbidden(e.to_string()))?,
    ))
}

/// GET /confidential/images
pub async fn get_image_catalog() -> Json<serde_json::Value> {
    let catalog = ImageCatalog::load(&crate::confidential::data_dir());
    ok_json(catalog.list())
}

/// GET /confidential/sovereign/status
pub async fn get_sovereign_status() -> Json<serde_json::Value> {
    ok_json(SovereignConfig::from_env())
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
