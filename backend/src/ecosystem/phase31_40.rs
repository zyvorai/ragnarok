// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phases 31–40: multicloud connectors, network marketplace, community sharing.

use kube::Client;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudConnectorInventory {
    pub provider: String,
    pub enabled: bool,
    pub region: Option<String>,
    pub instances: Vec<CloudInstanceRow>,
    pub sync_state: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudInstanceRow {
    pub id: String,
    pub name: String,
    pub instance_type: String,
    pub state: String,
    pub region: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MulticloudControlPlane {
    pub kubevirt_vms: u32,
    pub cloud_instances: u32,
    pub unified_total: u32,
    pub providers: Vec<CloudConnectorInventory>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationPlan {
    pub source: String,
    pub target: String,
    pub steps: Vec<String>,
    pub estimated_downtime_minutes: u32,
    pub advisory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MirroringManifest {
    pub format: String,
    pub namespace: String,
    pub manifest: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadBalancerPoolAdvice {
    pub metallb_detected: bool,
    pub ingress_classes: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencyMap {
    pub regions: Vec<LatencyRegionRow>,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencyRegionRow {
    pub region: String,
    pub peer: String,
    pub latency_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityTemplatePublishRequest {
    pub name: String,
    pub description: Option<String>,
    pub spec: serde_json::Value,
    pub confidential: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityTemplateRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub publisher: String,
    pub confidential: bool,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginRateRequest {
    pub rating: u8,
    pub review: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginRatingSummary {
    pub plugin_id: String,
    pub average_rating: f64,
    pub rating_count: u32,
    pub reviews: Vec<PluginReviewRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginReviewRow {
    pub username: String,
    pub rating: u8,
    pub review: String,
    pub created_at: String,
}

pub async fn aws_inventory_db(db: &DbPool) -> CloudConnectorInventory {
    crate::ecosystem::multicloud_sync::load_provider_inventory(
        db,
        "aws",
        "RAGNAROK_AWS_REGION",
        "RAGNAROK_AWS_INSTANCES_JSON",
    )
    .await
}

pub async fn azure_inventory_db(db: &DbPool) -> CloudConnectorInventory {
    crate::ecosystem::multicloud_sync::load_provider_inventory(
        db,
        "azure",
        "RAGNAROK_AZURE_REGION",
        "RAGNAROK_AZURE_INSTANCES_JSON",
    )
    .await
}

pub async fn gcp_inventory_db(db: &DbPool) -> CloudConnectorInventory {
    crate::ecosystem::multicloud_sync::load_provider_inventory(
        db,
        "gcp",
        "RAGNAROK_GCP_REGION",
        "RAGNAROK_GCP_INSTANCES_JSON",
    )
    .await
}

pub fn aws_inventory() -> CloudConnectorInventory {
    connector_inventory("aws", "RAGNAROK_AWS_REGION", "RAGNAROK_AWS_INSTANCES_JSON")
}

pub fn azure_inventory() -> CloudConnectorInventory {
    connector_inventory(
        "azure",
        "RAGNAROK_AZURE_REGION",
        "RAGNAROK_AZURE_INSTANCES_JSON",
    )
}

pub fn gcp_inventory() -> CloudConnectorInventory {
    connector_inventory("gcp", "RAGNAROK_GCP_REGION", "RAGNAROK_GCP_INSTANCES_JSON")
}

fn connector_inventory(
    provider: &str,
    region_key: &str,
    json_key: &str,
) -> CloudConnectorInventory {
    let region = std::env::var(region_key)
        .ok()
        .filter(|v| !v.trim().is_empty());
    let enabled = region.is_some()
        || std::env::var(json_key)
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);

    let instances = parse_instances_json(std::env::var(json_key).ok().as_deref(), provider);
    let sync_state = if enabled && !instances.is_empty() {
        "synced"
    } else if enabled {
        "configured"
    } else {
        "disabled"
    };

    CloudConnectorInventory {
        provider: provider.into(),
        enabled,
        region: region.clone(),
        instances,
        sync_state: sync_state.into(),
        hint: format!("Set {region_key} and optional {json_key} JSON array of instances"),
    }
}

fn parse_instances_json(raw: Option<&str>, provider: &str) -> Vec<CloudInstanceRow> {
    let Some(raw) = raw.filter(|s| !s.trim().is_empty()) else {
        return vec![];
    };
    #[derive(Deserialize)]
    struct Row {
        id: String,
        name: String,
        #[serde(default)]
        instance_type: String,
        #[serde(default = "default_state")]
        state: String,
        #[serde(default)]
        region: String,
    }
    fn default_state() -> String {
        "running".into()
    }
    serde_json::from_str::<Vec<Row>>(raw)
        .unwrap_or_default()
        .into_iter()
        .map(|r| CloudInstanceRow {
            id: r.id,
            name: r.name,
            instance_type: if r.instance_type.is_empty() {
                format!("{provider}-default")
            } else {
                r.instance_type
            },
            state: r.state,
            region: r.region,
        })
        .collect()
}

pub async fn multicloud_control_plane_db(
    db: &DbPool,
    client: Option<Client>,
) -> Result<MulticloudControlPlane> {
    let aws = aws_inventory_db(db).await;
    let azure = azure_inventory_db(db).await;
    let gcp = gcp_inventory_db(db).await;
    build_control_plane(client, aws, azure, gcp).await
}

pub async fn multicloud_control_plane(client: Option<Client>) -> Result<MulticloudControlPlane> {
    let aws = aws_inventory();
    let azure = azure_inventory();
    let gcp = gcp_inventory();
    build_control_plane(client, aws, azure, gcp).await
}

async fn build_control_plane(
    client: Option<Client>,
    aws: CloudConnectorInventory,
    azure: CloudConnectorInventory,
    gcp: CloudConnectorInventory,
) -> Result<MulticloudControlPlane> {
    let cloud_instances =
        aws.instances.len() as u32 + azure.instances.len() as u32 + gcp.instances.len() as u32;

    let kubevirt_vms = if let Some(c) = client {
        use crate::kube::scoped_list;
        use crate::namespace_scope::NamespaceScope;
        scoped_list::list_vms(c, &NamespaceScope::ClusterWide)
            .await
            .map(|v| v.len() as u32)
            .unwrap_or(0)
    } else {
        0
    };

    let status = if cloud_instances > 0 || kubevirt_vms > 0 {
        "operational"
    } else {
        "no_inventory"
    };

    Ok(MulticloudControlPlane {
        kubevirt_vms,
        cloud_instances,
        unified_total: kubevirt_vms + cloud_instances,
        providers: vec![aws, azure, gcp],
        status: status.into(),
    })
}

pub fn migration_plan(source: &str, target: &str) -> MigrationPlan {
    let steps = match (source, target) {
        ("aws", "kubevirt") | ("aws", "k8s") => vec![
            "Export AMI as QCOW2 or use lift-and-shift tool".into(),
            "Register measured image in Ragnarok catalog".into(),
            "Create VM with matching security profile".into(),
            "Validate attestation on confidential pools".into(),
        ],
        ("azure", "kubevirt") => vec![
            "Generalize Azure VM and export VHD".into(),
            "Convert to container disk or PVC".into(),
            "Create KubeVirt VM from template".into(),
        ],
        ("gcp", "kubevirt") => vec![
            "Create machine image snapshot".into(),
            "Import to cluster storage class".into(),
            "Provision VM via Ragnarok template".into(),
        ],
        _ => vec![
            "Inventory source workloads".into(),
            "Map network and storage dependencies".into(),
            "Pilot migrate one workload".into(),
            "Cut over with Velero backup/restore fallback".into(),
        ],
    };
    MigrationPlan {
        source: source.into(),
        target: target.into(),
        steps,
        estimated_downtime_minutes: 15,
        advisory: "Advisory only — validate with dry-run VM create before production cutover"
            .into(),
    }
}

pub async fn mirroring_manifest(namespace: &str, client: Option<&Client>) -> MirroringManifest {
    let mut notes =
        vec!["Apply in a dedicated mirror namespace; tune Cilium/CNI for your cluster".into()];
    if client.is_some() {
        notes.push(
            "Cluster client available — validate policies with kubectl apply --dry-run=client"
                .into(),
        );
    }
    let manifest = format!(
        r#"apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: traffic-mirror-{namespace}
  namespace: {namespace}
spec:
  podSelector: {{}}
  policyTypes:
    - Ingress
    - Egress
  ingress:
    - from:
        - namespaceSelector: {{}}
  egress:
    - to:
        - namespaceSelector:
            matchLabels:
              ragnarok.zyvor.dev/mirror-sink: "true"
"#
    );
    MirroringManifest {
        format: "kubernetes-network-policy".into(),
        namespace: namespace.into(),
        manifest,
        notes,
    }
}

pub async fn load_balancer_pools(client: Option<&Client>) -> LoadBalancerPoolAdvice {
    let mut ingress_classes = Vec::new();
    let mut metallb = std::env::var("RAGNAROK_METALLB_ENABLED")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if let Some(c) = client {
        use k8s_openapi::api::networking::v1::IngressClass;
        use kube::api::{Api, ListParams};
        let api: Api<IngressClass> = Api::all(c.clone());
        if let Ok(list) = api.list(&ListParams::default()).await {
            ingress_classes = list
                .items
                .into_iter()
                .filter_map(|ic| ic.metadata.name)
                .collect();
        }
        use k8s_openapi::api::core::v1::Namespace;
        let ns_api: Api<Namespace> = Api::all(c.clone());
        if let Ok(list) = ns_api
            .list(&ListParams::default().labels("pod-security.kubernetes.io/enforce=privileged"))
            .await
        {
            if list
                .items
                .iter()
                .any(|n| n.metadata.name.as_deref() == Some("metallb-system"))
            {
                metallb = true;
            }
        }
    }

    let mut recommendations = Vec::new();
    if !metallb {
        recommendations.push(
            "Install MetalLB or cloud LB integration for bare-metal LoadBalancer Services".into(),
        );
    }
    if ingress_classes.is_empty() {
        recommendations.push("Define an IngressClass for confidential hub ingress".into());
    } else {
        recommendations.push(format!(
            "IngressClasses present: {} — pin confidential services to a dedicated class",
            ingress_classes.join(", ")
        ));
    }

    LoadBalancerPoolAdvice {
        metallb_detected: metallb,
        ingress_classes,
        recommendations,
    }
}

pub fn latency_map() -> LatencyMap {
    let raw = std::env::var("RAGNAROK_REGION_LATENCY_JSON").unwrap_or_default();
    let regions = if raw.trim().is_empty() {
        default_latency_rows()
    } else {
        serde_json::from_str(&raw).unwrap_or_else(|_| default_latency_rows())
    };
    LatencyMap {
        recommendation: "Place edge pools in the lowest-latency region pair for user traffic"
            .into(),
        regions,
    }
}

fn default_latency_rows() -> Vec<LatencyRegionRow> {
    vec![
        LatencyRegionRow {
            region: "us-east-1".into(),
            peer: "eu-west-1".into(),
            latency_ms: 85,
        },
        LatencyRegionRow {
            region: "us-west-2".into(),
            peer: "ap-southeast-1".into(),
            latency_ms: 120,
        },
        LatencyRegionRow {
            region: "eu-central-1".into(),
            peer: "eu-west-1".into(),
            latency_ms: 25,
        },
    ]
}

pub async fn list_community_templates(db: &DbPool) -> Result<Vec<CommunityTemplateRow>> {
    let rows = sqlx::query_as::<_, (String, String, String, String, i64, String)>(
        "SELECT id, name, description, publisher, confidential, published_at
         FROM community_marketplace_templates ORDER BY published_at DESC",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, name, description, publisher, confidential, published_at)| CommunityTemplateRow {
                id,
                name,
                description,
                publisher,
                confidential: confidential != 0,
                published_at,
            },
        )
        .collect())
}

pub async fn publish_community_template(
    db: &DbPool,
    publisher: &str,
    req: CommunityTemplatePublishRequest,
) -> Result<CommunityTemplateRow> {
    if req.name.trim().is_empty() {
        return Err(AppError::ValidationError("name is required".into()));
    }
    let id = Uuid::new_v4().to_string();
    let description = req.description.unwrap_or_default();
    let spec_json = serde_json::to_string(&req.spec).unwrap_or_else(|_| "{}".into());
    let confidential = req.confidential.unwrap_or(false);

    sqlx::query(
        "INSERT INTO community_marketplace_templates (id, name, description, publisher, spec_json, confidential)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(req.name.trim())
    .bind(&description)
    .bind(publisher)
    .bind(&spec_json)
    .bind(if confidential { 1 } else { 0 })
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(CommunityTemplateRow {
        id,
        name: req.name,
        description,
        publisher: publisher.into(),
        confidential,
        published_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn rate_plugin(
    db: &DbPool,
    plugin_id: &str,
    username: &str,
    req: PluginRateRequest,
) -> Result<PluginRatingSummary> {
    if req.rating == 0 || req.rating > 5 {
        return Err(AppError::ValidationError("rating must be 1–5".into()));
    }
    let id = Uuid::new_v4().to_string();
    let review = req.review.unwrap_or_default();

    sqlx::query(
        "INSERT INTO plugin_ratings (id, plugin_id, username, rating, review)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(plugin_id, username) DO UPDATE SET rating = excluded.rating, review = excluded.review",
    )
    .bind(&id)
    .bind(plugin_id)
    .bind(username)
    .bind(req.rating as i64)
    .bind(&review)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    plugin_rating_summary(db, plugin_id).await
}

pub async fn plugin_rating_summary(db: &DbPool, plugin_id: &str) -> Result<PluginRatingSummary> {
    let rows = sqlx::query_as::<_, (String, i64, String, String)>(
        "SELECT username, rating, review, created_at FROM plugin_ratings
         WHERE plugin_id = ? ORDER BY created_at DESC LIMIT 50",
    )
    .bind(plugin_id)
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let rating_count = rows.len() as u32;
    let average_rating = if rows.is_empty() {
        0.0
    } else {
        rows.iter().map(|(_, r, _, _)| *r as f64).sum::<f64>() / rows.len() as f64
    };

    Ok(PluginRatingSummary {
        plugin_id: plugin_id.into(),
        average_rating,
        rating_count,
        reviews: rows
            .into_iter()
            .map(|(username, rating, review, created_at)| PluginReviewRow {
                username,
                rating: rating as u8,
                review,
                created_at,
            })
            .collect(),
    })
}

pub async fn all_plugin_ratings(db: &DbPool) -> Result<Vec<PluginRatingSummary>> {
    let ids: Vec<(String,)> =
        sqlx::query_as("SELECT DISTINCT plugin_id FROM plugin_ratings ORDER BY plugin_id")
            .fetch_all(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut out = Vec::new();
    for (id,) in ids {
        out.push(plugin_rating_summary(db, &id).await?);
    }
    Ok(out)
}
