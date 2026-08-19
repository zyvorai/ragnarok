// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Single aggregate response for the Confidential Hub page (`GET
//! /confidential/hub/bundle`). The page and its ~15 cards previously each fetched their
//! own data independently on mount -- ~24 near-simultaneous round trips, throttled by
//! the browser's per-origin connection cap into several seconds of visible loading.
//! Every field here is a direct call to the same service function the equivalent
//! individual route already calls (see `routes/confidential.rs`); those routes are
//! kept as-is for manual refresh actions, this is purely additive.

use kube::Client;
use serde::Serialize;
use std::collections::HashMap;

use crate::db::DbPool;
use crate::error::Result;
use crate::intelligence::types::PreviewFeatureResponse;

use super::firmware_inventory::FirmwareInventory;
use super::governance::ConfidentialAuditEvent;
use super::image::ImageManifest;
use super::kata_catalog::{KataCatalog, KataWorkloadTemplate};
use super::kata_inventory::{KataInventory, KataPreflight};
use super::network::NetworkTrustScore;
use super::platform_summary::PlatformSummary;
use super::runtime_pool::RuntimePoolEntry;
use super::sovereign::SovereignStatus;
use super::spire::SpireStatus;
use super::trust_enforcement::QuarantineRecord;

/// The GPU-quota-usage endpoint returned an ad-hoc `serde_json::json!()` shape; named
/// here so the bundle field has a real type instead of a loose `Value`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuQuotaUsage {
    pub namespace: String,
    pub gpu_pool_workloads: u32,
    pub max_gpu_confidential_pods: Option<i64>,
    pub max_snp_vms: Option<i64>,
    pub max_confidential_vcpu: Option<i64>,
    pub at_limit: bool,
}

const FABRIC_FEATURES: &[&str] = &[
    "unified-preflight",
    "spiffe",
    "gpu-snp",
    "side-channel",
    "ai-trust-engine",
    "governance-enforcement",
    "audit-export",
    "operator-sync",
    "capacity-marketplace",
    "self-tuning",
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialHubBundle {
    pub capabilities: serde_json::Value,
    pub fleet_trust_scores: Vec<NetworkTrustScore>,
    pub sovereign: SovereignStatus,
    pub images: Vec<ImageManifest>,
    pub runtime_pools: Vec<RuntimePoolEntry>,
    pub fabric_readiness: serde_json::Value,
    pub platform_summary: PlatformSummary,
    pub firmware_inventory: Option<FirmwareInventory>,
    pub gpu_quota_usage: Option<GpuQuotaUsage>,
    pub kata_templates: Vec<KataWorkloadTemplate>,
    pub kata_catalog: KataCatalog,
    pub kata_inventory: KataInventory,
    pub kata_preflight: KataPreflight,
    pub fabric_feature_status: HashMap<String, PreviewFeatureResponse>,
    pub monitoring_dashboards: crate::routes::dashboards::DashboardListResponse,
    pub trust_domains: Vec<super::governance::TrustDomain>,
    pub confidential_audit: Vec<ConfidentialAuditEvent>,
    pub spire_status: SpireStatus,
    pub quarantine: Vec<QuarantineRecord>,
    pub composite_status: super::aether_client::CompositeStatus,
}

/// Capabilities: mirrors `routes/confidential.rs::get_capabilities`'s ad-hoc JSON shape.
async fn build_capabilities(client: Option<Client>, cluster_name: &str) -> serde_json::Value {
    let host = super::tee::probe_host_tee();
    let mut clusters = Vec::new();
    if let Some(c) = client {
        if let Ok(inv) = super::cluster_tee::inventory_cluster(c, cluster_name).await {
            clusters = inv;
        }
    }
    let caps = super::tee::capabilities_with_inventory(host, clusters);
    let caps_value = serde_json::to_value(&caps).unwrap_or_else(|_| serde_json::json!({}));
    let mode = match super::quote_verify::attestation_mode() {
        super::quote_verify::AttestationMode::Strict => "strict",
        super::quote_verify::AttestationMode::PolicyOnly => "policy-only",
        super::quote_verify::AttestationMode::Simulated => "simulated",
    };
    serde_json::json!({
        "host": caps_value.get("host"),
        "clusters": caps_value.get("clusters"),
        "supportedRuntimeClasses": caps_value.get("supportedRuntimeClasses"),
        "attestationMode": mode,
        "quoteTools": super::quote_verify::quote_tool_status(),
        "schedulerWebhook": crate::routes::confidential::scheduler_webhook_status(),
    })
}

/// Fleet trust scores: mirrors `routes/confidential.rs::get_trust_scores_fleet`.
async fn build_fleet_trust_scores(client: Client, default_namespace: &str) -> Vec<NetworkTrustScore> {
    let Ok(vms) = crate::kube::virt::list_vms(client, default_namespace).await else {
        return Vec::new();
    };
    let svc = super::AttestationService::new(super::data_dir());
    let mut pairs = Vec::new();
    for kube_vm in vms {
        if let Some(name) = kube_vm.metadata.name.clone() {
            if let Some(conf) = super::kubevirt::confidential_from_labels(&kube_vm.metadata) {
                pairs.push((name, conf));
            }
        }
    }
    let refs: Vec<(&str, &super::ConfidentialVmSpec)> =
        pairs.iter().map(|(n, c)| (n.as_str(), c)).collect();
    super::trust::fleet_trust_scores(&refs, &svc)
}

/// GPU quota usage: mirrors `routes/confidential.rs::get_gpu_quota_usage`, defaulting to
/// the cluster's default namespace (no per-request query param in a bulk load).
async fn build_gpu_quota_usage(
    db: &DbPool,
    client: Client,
    namespace: &str,
) -> Result<GpuQuotaUsage> {
    let pods: kube::Api<k8s_openapi::api::core::v1::Pod> = kube::Api::all(client);
    let list = pods
        .list(&kube::api::ListParams::default())
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;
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
    let quota = crate::middleware::quota::fetch_namespace_quota(db, namespace).await?;
    Ok(GpuQuotaUsage {
        namespace: namespace.to_string(),
        gpu_pool_workloads: gpu_workloads,
        max_gpu_confidential_pods: quota.as_ref().and_then(|q| q.max_gpu_confidential_pods),
        max_snp_vms: quota.as_ref().and_then(|q| q.max_snp_vms),
        max_confidential_vcpu: quota.as_ref().and_then(|q| q.max_confidential_vcpu),
        at_limit: quota
            .as_ref()
            .and_then(|q| q.max_gpu_confidential_pods)
            .map(|max| gpu_workloads as i64 >= max)
            .unwrap_or(false),
    })
}

pub async fn build_hub_bundle(
    db: &DbPool,
    client: Option<Client>,
    config: &crate::config::Config,
    cluster_name: &str,
    default_namespace: &str,
    is_admin: bool,
) -> Result<ConfidentialHubBundle> {
    let composite = super::aether_client::composite_status(config).await;
    let spire = super::spire::status();

    let pools = super::runtime_pool::list_runtime_pools(client.clone()).await;
    let ready = pools.iter().filter(|p| p.status.phase == "Ready").count();
    let probes = super::fabric_probes::probe_cluster(client.as_ref()).await;
    let fabric_readiness = super::apply_profile::fabric_readiness(
        composite.aether_reachable,
        spire.enabled,
        spire.agent_reachable,
        pools.len(),
        ready,
        &probes,
    );

    let platform_summary = super::platform_summary::build_platform_summary(
        db,
        client.clone(),
        composite.aether_reachable,
    )
    .await?;

    let capabilities = build_capabilities(client.clone(), cluster_name).await;
    let fleet_trust_scores = match client.clone() {
        Some(c) => build_fleet_trust_scores(c, default_namespace).await,
        None => Vec::new(),
    };
    let firmware_inventory = match client.clone() {
        Some(c) => super::firmware_inventory::collect_firmware_inventory(c).await.ok(),
        None => None,
    };
    let gpu_quota_usage = match client.clone() {
        Some(c) => build_gpu_quota_usage(db, c, default_namespace).await.ok(),
        None => None,
    };

    let kata_inventory = super::kata_inventory::inventory(client.as_ref()).await;
    let kata_preflight = super::kata_inventory::preflight(client.as_ref()).await;

    let fabric_feature_status: HashMap<String, PreviewFeatureResponse> = FABRIC_FEATURES
        .iter()
        .map(|f| (f.to_string(), crate::routes::intelligence::feature_status(f)))
        .collect();

    // GET /governance/trust-domains and GET /governance/confidential-audit are
    // admin_routes-only; since we call the service functions directly rather than
    // through those routes' require_admin layer, re-enforce it here.
    let (trust_domains, confidential_audit) = if is_admin {
        (
            super::governance::list_trust_domains(db).await?,
            super::governance::list_audit(db, 100).await?,
        )
    } else {
        (Vec::new(), Vec::new())
    };

    let quarantine = super::trust_enforcement::QuarantineStore::load(&super::data_dir()).list();

    Ok(ConfidentialHubBundle {
        capabilities,
        fleet_trust_scores,
        sovereign: super::sovereign::sovereign_status(),
        images: super::image::ImageCatalog::load(&super::data_dir()).list(),
        runtime_pools: pools,
        fabric_readiness,
        platform_summary,
        firmware_inventory,
        gpu_quota_usage,
        kata_templates: super::kata_catalog::build_templates(),
        kata_catalog: super::kata_catalog::build_catalog(),
        kata_inventory,
        kata_preflight,
        fabric_feature_status,
        monitoring_dashboards: crate::routes::dashboards::DashboardListResponse {
            grafana_url: config.grafana_url.clone(),
            dashboards: crate::routes::dashboards::catalog(),
        },
        trust_domains,
        confidential_audit,
        spire_status: spire,
        quarantine,
        composite_status: composite,
    })
}
