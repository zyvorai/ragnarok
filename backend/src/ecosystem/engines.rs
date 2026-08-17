// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Advisory engines for ecosystem phases 18–30.

use kube::Client;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::namespace_scope::NamespaceScope;
use crate::services::security_service::SecurityService;
use crate::services::velero_service::VeleroService;
use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplianceReport {
    pub score: u32,
    pub grade: String,
    pub controls_passed: u32,
    pub controls_total: u32,
    pub findings: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossClusterOptimize {
    pub clusters: Vec<CrossClusterRow>,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossClusterRow {
    pub cluster_id: String,
    pub name: String,
    pub score: f64,
    pub ready_nodes: u32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateMarketplace {
    pub total: u32,
    pub community: u32,
    pub tenant: u32,
    pub listings: Vec<TemplateListing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateListing {
    pub id: String,
    pub name: String,
    pub source: String,
    pub confidential: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMarketplace {
    pub total: u32,
    pub curated: u32,
    pub registered: u32,
    pub listings: Vec<PluginListing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginListing {
    pub id: String,
    pub name: String,
    pub source: String,
    pub verified: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrAutomationStatus {
    pub velero_installed: bool,
    pub backup_count: u32,
    pub schedule_count: u32,
    pub restore_count: u32,
    pub automation_ready: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MirroringAdvisor {
    pub score: u32,
    pub network_policies: u32,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MulticloudInventory {
    pub providers: Vec<CloudProviderRow>,
    pub unified_total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudProviderRow {
    pub provider: String,
    pub enabled: bool,
    pub instances: u32,
    pub status: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForecastMethod {
    pub method: String,
    pub version: String,
    pub description: String,
    pub lstm_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoscalingAdvisor {
    pub policy: String,
    pub suggestions: Vec<String>,
    pub active_signals: u32,
    pub rl_enabled: bool,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FederatedLearningStatus {
    pub enabled: bool,
    pub peers: u32,
    pub sync_state: String,
    pub registered_clusters: u32,
    pub model_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeClusterRegistry {
    pub sites: Vec<EdgeSite>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSite {
    pub name: String,
    pub region: String,
    pub latency_ms: u32,
    pub pools_ready: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostAttribution {
    pub namespaces: Vec<NamespaceCostRow>,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamespaceCostRow {
    pub namespace: String,
    pub cpu_hours: f64,
    pub memory_gib_hours: f64,
    pub estimated_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeroTrustScore {
    pub score: u32,
    pub network_policies: u32,
    pub mesh_detected: bool,
    pub gaps: Vec<String>,
}

pub async fn compliance_report(
    state: &AppState,
    cluster_id: Option<&str>,
) -> Result<ComplianceReport> {
    let security = {
        let svc = SecurityService::new(state.cluster_manager.clone());
        svc.scan_cluster(cluster_id, NamespaceScope::ClusterWide)
            .await
            .ok()
    };

    let audit_count = crate::confidential::governance::count_audit(&state.db)
        .await
        .unwrap_or(0);
    let domains = crate::confidential::governance::list_trust_domains(&state.db)
        .await
        .unwrap_or_default();

    let mut passed = 0u32;
    let mut total = 6u32;
    let mut findings = Vec::new();
    let mut recommendations = Vec::new();

    if security
        .as_ref()
        .map(|s| s.average_score >= 70.0)
        .unwrap_or(false)
    {
        passed += 1;
    } else {
        findings.push("Cluster security average below 70".into());
        recommendations.push("Review /security report and remediate critical VM findings".into());
    }

    if audit_count > 0 {
        passed += 1;
    } else {
        findings.push("No confidential audit events recorded".into());
        recommendations.push("Enable confidential mutations to populate audit log".into());
    }

    if !domains.is_empty() {
        passed += 1;
    } else {
        findings.push("No trust domains configured".into());
        recommendations.push("Define trust domains before multi-tenant production".into());
    }

    let trust_policy = !std::env::var("RAGNAROK_TRUST_POLICY")
        .unwrap_or_default()
        .trim()
        .is_empty();
    if trust_policy {
        passed += 1;
    } else {
        recommendations.push("Validate and set RAGNAROK_TRUST_POLICY for production".into());
    }

    let enforce = std::env::var("RAGNAROK_TRUST_ENFORCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if enforce {
        passed += 1;
    }

    let spire = crate::confidential::spire::status();
    if !spire.enabled || spire.agent_reachable {
        passed += 1;
    } else if spire.enabled {
        findings.push("SPIRE enabled but agent unreachable".into());
    }

    let score = ((passed as f64 / total as f64) * 100.0).round() as u32;
    let grade = if score >= 85 {
        "A"
    } else if score >= 70 {
        "B"
    } else if score >= 55 {
        "C"
    } else {
        "D"
    };

    Ok(ComplianceReport {
        score,
        grade: grade.into(),
        controls_passed: passed,
        controls_total: total,
        findings,
        recommendations,
    })
}

pub async fn cross_cluster_optimize(
    state: &AppState,
    client: Option<Client>,
) -> Result<CrossClusterOptimize> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, name, is_default FROM clusters ORDER BY is_default DESC, name ASC",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut out = Vec::new();
    let mut best: Option<(String, f64)> = None;

    for (id, name, is_default) in rows {
        let mut ready_nodes = 0u32;
        let mut notes = String::new();
        if is_default != 0 {
            if let Some(ref c) = client {
                ready_nodes = count_ready_nodes(c).await;
                notes = format!("{ready_nodes} ready nodes");
            } else {
                notes = "No live client".into();
            }
        } else {
            notes = "Registered cluster — attach kubeconfig for live metrics".into();
        }
        let score = if ready_nodes > 0 {
            70.0 + (ready_nodes as f64).min(30.0)
        } else if is_default != 0 {
            40.0
        } else {
            25.0
        };
        if best.as_ref().map(|(_, s)| score > *s).unwrap_or(true) {
            best = Some((name.clone(), score));
        }
        out.push(CrossClusterRow {
            cluster_id: id,
            name,
            score,
            ready_nodes,
            notes,
        });
    }

    let recommendation = best
        .map(|(n, s)| format!("Prefer cluster '{n}' for new workloads (score {s:.0})"))
        .unwrap_or_else(|| "Register clusters via /clusters for cross-cluster optimization".into());

    Ok(CrossClusterOptimize {
        clusters: out,
        recommendation,
    })
}

async fn count_ready_nodes(client: &Client) -> u32 {
    use k8s_openapi::api::core::v1::Node;
    use kube::api::{Api, ListParams};
    let api: Api<Node> = Api::all(client.clone());
    let Ok(list) = api.list(&ListParams::default()).await else {
        return 0;
    };
    list.items
        .iter()
        .filter(|n| {
            n.status
                .as_ref()
                .and_then(|s| s.conditions.as_ref())
                .is_some_and(|conds| {
                    conds
                        .iter()
                        .any(|c| c.type_ == "Ready" && c.status == "True")
                })
        })
        .count() as u32
}

pub async fn template_marketplace(state: &AppState) -> Result<TemplateMarketplace> {
    let tenant = state.template_service.list().await.unwrap_or_default();
    let mut listings: Vec<TemplateListing> = builtin_templates();
    let tenant_count = tenant.len() as u32;
    for t in tenant {
        listings.push(TemplateListing {
            id: t.id.clone(),
            name: t.name.clone(),
            source: "tenant".into(),
            confidential: t.name.to_lowercase().contains("confidential")
                || t.description.to_lowercase().contains("confidential"),
            description: t.description.clone(),
        });
    }
    let community = listings.iter().filter(|l| l.source == "community").count() as u32;
    Ok(TemplateMarketplace {
        total: listings.len() as u32,
        community,
        tenant: tenant_count,
        listings,
    })
}

fn builtin_templates() -> Vec<TemplateListing> {
    vec![
        TemplateListing {
            id: "community-ubuntu-snp".into(),
            name: "Ubuntu 22.04 confidential".into(),
            source: "community".into(),
            confidential: true,
            description: "Standard confidential VM with SEV-SNP profile".into(),
        },
        TemplateListing {
            id: "community-kata-gpu".into(),
            name: "Kata GPU inference".into(),
            source: "community".into(),
            confidential: true,
            description: "Kata workload template for GPU SNP pools".into(),
        },
        TemplateListing {
            id: "community-dev-small".into(),
            name: "Dev sandbox small".into(),
            source: "community".into(),
            confidential: false,
            description: "2 vCPU / 4Gi for development".into(),
        },
    ]
}

pub async fn plugin_marketplace(state: &AppState) -> Result<PluginMarketplace> {
    let registered = state.plugin_service.list_plugins().await;
    let reg_count = registered.plugins.len() as u32;
    let mut listings = curated_plugins();
    let curated = listings.len() as u32;
    for p in registered.plugins {
        listings.push(PluginListing {
            id: p.id.clone(),
            name: p.name.clone(),
            source: "registered".into(),
            verified: false,
            description: p.description.clone(),
        });
    }
    Ok(PluginMarketplace {
        total: listings.len() as u32,
        curated,
        registered: reg_count,
        listings,
    })
}

fn curated_plugins() -> Vec<PluginListing> {
    vec![
        PluginListing {
            id: "zyvor-confidential-audit".into(),
            name: "Confidential audit exporter".into(),
            source: "curated".into(),
            verified: true,
            description: "Export NDJSON audit to S3".into(),
        },
        PluginListing {
            id: "zyvor-velero-hooks".into(),
            name: "Velero VM hooks".into(),
            source: "curated".into(),
            verified: true,
            description: "Pre/post backup hooks for KubeVirt".into(),
        },
    ]
}

pub async fn dr_automation_status(
    state: &AppState,
    client: Option<Client>,
) -> Result<DrAutomationStatus> {
    let mut notes = Vec::new();
    let Some(c) = client else {
        return Ok(DrAutomationStatus {
            velero_installed: false,
            backup_count: 0,
            schedule_count: 0,
            restore_count: 0,
            automation_ready: false,
            notes: vec!["No cluster client".into()],
        });
    };

    let velero_ns = state.config.velero_namespace.clone();
    let backups = VeleroService::list_backups(c.clone(), &velero_ns)
        .await
        .unwrap_or_default();
    let restores = VeleroService::list_restores(c.clone(), &velero_ns)
        .await
        .unwrap_or_default();
    let schedules =
        sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM backup_policies WHERE enabled = 1")
            .fetch_one(&state.db)
            .await
            .map(|r| r.0 as u32)
            .unwrap_or(0);

    let velero_installed = !backups.is_empty() || schedules > 0 || !restores.is_empty();
    if !velero_installed {
        notes.push("Install Velero and enable backup policies on Platform".into());
    }
    if schedules == 0 {
        notes.push("No enabled backup policies — create one on Platform → Backups".into());
    }

    Ok(DrAutomationStatus {
        velero_installed,
        backup_count: backups.len() as u32,
        schedule_count: schedules,
        restore_count: restores.len() as u32,
        automation_ready: velero_installed && schedules > 0,
        notes,
    })
}

pub async fn mirroring_advisor(client: Option<&Client>) -> Result<MirroringAdvisor> {
    let mut policy_count = 0u32;
    if let Some(c) = client {
        use k8s_openapi::api::networking::v1::NetworkPolicy;
        use kube::api::{Api, ListParams};
        let api: Api<NetworkPolicy> = Api::all(c.clone());
        if let Ok(list) = api.list(&ListParams::default()).await {
            policy_count = list.items.len() as u32;
        }
    }
    let score = policy_count.min(10) * 10;
    let mut recommendations = Vec::new();
    if policy_count == 0 {
        recommendations
            .push("Apply k8s/base/network-policies.yaml for baseline segmentation".into());
    } else {
        recommendations.push(
            "Consider Cilium Hubble for flow visibility (docs/CILIUM_NETPOL_CHECKLIST.md)".into(),
        );
    }
    recommendations.push("Use dedicated mirror namespace for packet capture workloads".into());
    Ok(MirroringAdvisor {
        score,
        network_policies: policy_count,
        recommendations,
    })
}

pub fn multicloud_inventory() -> MulticloudInventory {
    let providers = vec![
        cloud_row("aws", "RAGNAROK_AWS_REGION"),
        cloud_row("azure", "RAGNAROK_AZURE_SUBSCRIPTION"),
        cloud_row("gcp", "RAGNAROK_GCP_PROJECT"),
    ];
    let unified_total = providers.iter().map(|p| p.instances).sum();
    MulticloudInventory {
        providers,
        unified_total,
    }
}

fn cloud_row(provider: &str, env_key: &str) -> CloudProviderRow {
    let enabled = std::env::var(env_key)
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    CloudProviderRow {
        provider: provider.into(),
        enabled,
        instances: if enabled {
            std::env::var(format!(
                "RAGNAROK_{}_INSTANCE_COUNT",
                provider.to_uppercase()
            ))
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
        } else {
            0
        },
        status: if enabled {
            "configured".into()
        } else {
            "stub".into()
        },
        hint: format!("Set {env_key} to enable {provider} inventory sync (Phase 31–33)"),
    }
}

pub fn forecast_method() -> ForecastMethod {
    ForecastMethod {
        method: "exponential_smoothing".into(),
        version: "v1.1-hybrid".into(),
        description:
            "Linear extrapolation from Prometheus; LSTM hybrid at GET /intelligence/forecast/lstm"
                .into(),
        lstm_available: true,
    }
}

pub async fn autoscaling_advisor(
    metrics: &crate::services::metrics_service::MetricsService,
    client: Option<kube::Client>,
) -> Result<AutoscalingAdvisor> {
    use crate::intelligence::engines::SelfTuningEngine;

    let policy = std::env::var("RAGNAROK_AUTONOMY_POLICY").unwrap_or_else(|_| "suggest".into());
    let tuning = SelfTuningEngine::status(metrics, client).await.ok();
    let mut suggestions = vec![
        "Review self-tuning signals before enabling auto_low_risk".into(),
        "Pair RL advisor with incident graph for rollback safety".into(),
    ];
    let mut recommendations = Vec::new();
    let active_signals = tuning
        .as_ref()
        .map(|t| t.active_signals.len() as u32)
        .unwrap_or(0);

    if let Some(t) = tuning {
        for sig in &t.active_signals {
            suggestions.push(format!("[{}] {}", sig.severity, sig.summary));
        }
        for rec in &t.recommendations {
            recommendations.push(rec.title.clone());
        }
    }

    Ok(AutoscalingAdvisor {
        policy: policy.clone(),
        suggestions,
        active_signals,
        rl_enabled: policy != "off",
        recommendations,
    })
}

pub async fn federated_learning_status(db: &crate::db::DbPool) -> Result<FederatedLearningStatus> {
    let env_peers = std::env::var("RAGNAROK_FL_PEERS")
        .ok()
        .map(|v| v.split(',').filter(|s| !s.trim().is_empty()).count() as u32)
        .unwrap_or(0);
    let registered: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM clusters")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    let peers = env_peers.max(registered as u32);
    let sync_state = if peers > 1 {
        "synchronized"
    } else if peers == 1 {
        "single-cluster"
    } else {
        "disabled"
    };
    Ok(FederatedLearningStatus {
        enabled: peers > 0,
        peers,
        sync_state: sync_state.into(),
        registered_clusters: registered as u32,
        model_version: std::env::var("RAGNAROK_FL_MODEL_VERSION")
            .unwrap_or_else(|_| "v1-heuristic".into()),
    })
}

pub async fn edge_cluster_registry(
    db: &crate::db::DbPool,
    client: Option<kube::Client>,
) -> Result<EdgeClusterRegistry> {
    crate::ecosystem::edge_registry::edge_cluster_registry(db, client).await
}

pub async fn cost_attribution(state: &AppState, client: Option<Client>) -> Result<CostAttribution> {
    let mut rows = Vec::new();
    if let Some(c) = client {
        use k8s_openapi::api::core::v1::Pod;
        use kube::api::{Api, ListParams};
        let api: Api<Pod> = Api::all(c);
        if let Ok(list) = api.list(&ListParams::default()).await {
            use std::collections::HashMap;
            let mut by_ns: HashMap<String, (f64, f64)> = HashMap::new();
            for pod in list.items {
                let ns = pod.metadata.namespace.unwrap_or_else(|| "default".into());
                let cpu: f64 = pod
                    .spec
                    .as_ref()
                    .and_then(|s| s.containers.first())
                    .and_then(|c| c.resources.as_ref())
                    .and_then(|r| r.requests.as_ref())
                    .and_then(|req| req.get("cpu"))
                    .map(|q| parse_cpu(q.0.as_str()))
                    .unwrap_or(0.1);
                let mem: f64 = pod
                    .spec
                    .as_ref()
                    .and_then(|s| s.containers.first())
                    .and_then(|c| c.resources.as_ref())
                    .and_then(|r| r.requests.as_ref())
                    .and_then(|req| req.get("memory"))
                    .map(|q| parse_mem_gi(q.0.as_str()))
                    .unwrap_or(0.5);
                let e = by_ns.entry(ns).or_insert((0.0, 0.0));
                e.0 += cpu;
                e.1 += mem;
            }
            for (namespace, (cpu, mem)) in by_ns {
                rows.push(NamespaceCostRow {
                    namespace,
                    cpu_hours: cpu * 730.0,
                    memory_gib_hours: mem * 730.0,
                    estimated_usd: cpu * 730.0 * 0.04 + mem * 730.0 * 0.01,
                });
            }
            rows.sort_by(|a, b| b.estimated_usd.partial_cmp(&a.estimated_usd).unwrap());
        }
    }
    let _ = state;
    Ok(CostAttribution {
        namespaces: rows,
        currency: "USD".into(),
    })
}

fn parse_cpu(s: &str) -> f64 {
    if let Some(m) = s.strip_suffix('m') {
        m.parse::<f64>().unwrap_or(100.0) / 1000.0
    } else {
        s.parse().unwrap_or(0.1)
    }
}

fn parse_mem_gi(s: &str) -> f64 {
    if let Some(g) = s.strip_suffix("Gi") {
        g.parse().unwrap_or(0.5)
    } else if let Some(m) = s.strip_suffix("Mi") {
        m.parse::<f64>().unwrap_or(512.0) / 1024.0
    } else {
        0.5
    }
}

pub async fn zero_trust_score(client: Option<&Client>) -> Result<ZeroTrustScore> {
    let mirroring = mirroring_advisor(client).await?;
    let mesh_env = std::env::var("RAGNAROK_SERVICE_MESH")
        .map(|v| v == "istio" || v == "linkerd")
        .unwrap_or(false);
    let mesh_k8s = if let Some(c) = client {
        use k8s_openapi::api::core::v1::Namespace;
        use kube::api::{Api, ListParams};
        let api: Api<Namespace> = Api::all(c.clone());
        api.list(&ListParams::default())
            .await
            .map(|list| {
                list.items.iter().any(|ns| {
                    ns.metadata
                        .name
                        .as_deref()
                        .is_some_and(|n| n == "istio-system" || n == "linkerd")
                })
            })
            .unwrap_or(false)
    } else {
        false
    };
    let mesh = mesh_env || mesh_k8s;
    let mut score = mirroring.score / 2;
    if mirroring.network_policies >= 3 {
        score += 30;
    }
    if mesh {
        score += 20;
    }
    score = score.min(100);
    let mut gaps = Vec::new();
    if !mesh {
        gaps.push("No service mesh detected (set RAGNAROK_SERVICE_MESH)".into());
    }
    if mirroring.network_policies < 3 {
        gaps.push("Insufficient NetworkPolicy coverage".into());
    }
    Ok(ZeroTrustScore {
        score,
        network_policies: mirroring.network_policies,
        mesh_detected: mesh,
        gaps,
    })
}
