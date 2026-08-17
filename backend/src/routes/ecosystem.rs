// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Platform ecosystem API — phase catalog and v1.1+ advisory endpoints.

use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::ecosystem::edge_registry::{register_edge_cluster, RegisterEdgeClusterRequest};
use crate::ecosystem::engines::{
    autoscaling_advisor, compliance_report, cost_attribution, cross_cluster_optimize,
    dr_automation_status, edge_cluster_registry, federated_learning_status, forecast_method,
    mirroring_advisor, multicloud_inventory, plugin_marketplace, template_marketplace,
    zero_trust_score,
};
use crate::ecosystem::multicloud_sync::{sync_from_env, sync_from_proxy, CloudSyncRequest};
use crate::ecosystem::phase31_40::{
    all_plugin_ratings, aws_inventory_db, azure_inventory_db, gcp_inventory_db, latency_map,
    list_community_templates, load_balancer_pools, migration_plan, mirroring_manifest,
    multicloud_control_plane_db, plugin_rating_summary, publish_community_template, rate_plugin,
    CommunityTemplatePublishRequest, PluginRateRequest,
};
use crate::ecosystem::phases::catalog;
use crate::error::Result;
use crate::middleware::cluster::ClusterContext;
use crate::routes::cluster_opt;
use crate::services::auth_service::Claims;
use crate::AppState;

fn ok_json<T: serde::Serialize>(data: T) -> Json<serde_json::Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Deserialize)]
struct MigrationPlanQuery {
    #[serde(default = "default_source")]
    source: String,
    #[serde(default = "default_target")]
    target: String,
}

fn default_source() -> String {
    "aws".into()
}

fn default_target() -> String {
    "kubevirt".into()
}

#[derive(Debug, Deserialize)]
struct MirroringManifestQuery {
    #[serde(default = "default_mirror_ns")]
    namespace: String,
}

fn default_mirror_ns() -> String {
    "traffic-mirror".into()
}

pub fn ecosystem_routes() -> Router<AppState> {
    Router::new()
        .route("/phases", get(get_phases))
        .route("/ecosystem/summary", get(get_ecosystem_summary))
        .route("/compliance/report", get(get_compliance_report))
        .route("/cross-cluster/optimize", get(get_cross_cluster_optimize))
        .route("/templates/marketplace", get(get_template_marketplace))
        .route("/plugins/marketplace", get(get_plugin_marketplace))
        .route("/network/mirroring-advisor", get(get_mirroring_advisor))
        .route("/multicloud/inventory", get(get_multicloud_inventory))
        .route("/multicloud/aws/inventory", get(get_aws_inventory))
        .route("/multicloud/azure/inventory", get(get_azure_inventory))
        .route("/multicloud/gcp/inventory", get(get_gcp_inventory))
        .route(
            "/multicloud/control-plane",
            get(get_multicloud_control_plane),
        )
        .route("/multicloud/migration/plan", get(get_migration_plan))
        .route("/network/mirroring-manifest", get(get_mirroring_manifest))
        .route("/network/load-balancer-pools", get(get_load_balancer_pools))
        .route("/network/latency-map", get(get_latency_map))
        .route(
            "/templates/community",
            get(get_community_templates).post(post_community_template),
        )
        .route("/plugins/ratings", get(get_all_plugin_ratings))
        .route(
            "/plugins/{plugin_id}/ratings",
            get(get_plugin_ratings).post(post_plugin_rating),
        )
        .route(
            "/multicloud/sync",
            post(post_multicloud_sync).get(get_multicloud_sync_env),
        )
        .route(
            "/edge/clusters",
            get(get_edge_clusters).post(post_edge_cluster),
        )
        .route("/cost/attribution", get(get_cost_attribution))
        .route("/security/zero-trust-score", get(get_zero_trust_score))
        .merge(crate::ecosystem::energy_grid::energy_grid_routes())
        .merge(crate::ecosystem::edge_ai_v8::edge_ai_v8_routes())
        .merge(crate::ecosystem::finance_trading::finance_trading_routes())
        .merge(crate::ecosystem::defense_tactical::defense_tactical_routes())
        .merge(crate::ecosystem::biotech_compute::biotech_compute_routes())
        .merge(crate::ecosystem::climate_carbon::climate_carbon_routes())
        .merge(crate::ecosystem::telco_5g::telco_5g_routes())
        .merge(crate::ecosystem::water_utility::water_utility_routes())
        .merge(crate::ecosystem::hyperscale_v7::hyperscale_v7_routes())
        .merge(crate::ecosystem::quantum_edge_v6::quantum_edge_v6_routes())
        .merge(crate::ecosystem::swarm_robotics::swarm_robotics_routes())
        .route("/multicloud/sync/live", get(get_multicloud_sync_live))
        .merge(crate::ecosystem::phase41_90::phase41_90_routes())
        .merge(crate::ecosystem::phase91_140::phase91_140_routes())
        .merge(crate::ecosystem::phase141_190::phase141_190_routes())
        .merge(crate::ecosystem::phase191_390::phase191_390_routes())
        .merge(crate::ecosystem::phase391_690::phase391_690_routes())
        .merge(crate::ecosystem::phase691_740::phase691_740_routes())
        .merge(crate::ecosystem::phase741_790::phase741_790_routes())
        .merge(crate::ecosystem::phase791_840::phase791_840_routes())
        .merge(crate::ecosystem::phase841_890::phase841_890_routes())
        .merge(crate::ecosystem::agentic_platform::agentic_platform_routes())
        .merge(crate::ecosystem::api_unification::api_unification_routes())
        .merge(crate::ecosystem::autonomous_ops::autonomous_ops_routes())
        .merge(crate::ecosystem::platform_meta_v5::platform_meta_v5_routes())
        .merge(crate::ecosystem::sovereign_cloud_v3::sovereign_cloud_v3_routes())
}

pub fn ecosystem_intelligence_routes() -> Router<AppState> {
    Router::new()
        .route("/forecast/method", get(get_forecast_method))
        .route("/forecast/lstm", get(get_lstm_forecast))
        .route("/autoscaling/advisor", get(get_autoscaling_advisor))
        .route(
            "/federated-learning/status",
            get(get_federated_learning_status),
        )
        .merge(crate::ecosystem::transformer_nlp::transformer_nlp_routes())
}

/// GET /backups/dr/status — registered on backup routes separately.
pub async fn get_dr_status(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    let status = dr_automation_status(&state, client).await?;
    Ok(ok_json(status))
}

async fn get_phases() -> Json<serde_json::Value> {
    ok_json(catalog())
}

async fn get_ecosystem_summary() -> Json<serde_json::Value> {
    let cat = catalog();
    ok_json(json!({
        "fromPhase": cat.from_phase,
        "toPhase": cat.to_phase,
        "shipped": cat.shipped,
        "scaffold": cat.scaffold,
        "planned": cat.planned,
        "total": cat.phases.len(),
    }))
}

async fn get_compliance_report(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let report = compliance_report(&state, cluster_opt(&cluster)).await?;
    Ok(ok_json(report))
}

async fn get_cross_cluster_optimize(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    let out = cross_cluster_optimize(&state, client).await?;
    Ok(ok_json(out))
}

async fn get_template_marketplace(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(template_marketplace(&state).await?))
}

async fn get_plugin_marketplace(State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(plugin_marketplace(&state).await?))
}

async fn get_mirroring_advisor(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(mirroring_advisor(client.as_ref()).await?))
}

async fn get_multicloud_inventory() -> Json<serde_json::Value> {
    ok_json(multicloud_inventory())
}

async fn get_aws_inventory(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok_json(aws_inventory_db(&state.db).await)
}

async fn get_azure_inventory(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok_json(azure_inventory_db(&state.db).await)
}

async fn get_gcp_inventory(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok_json(gcp_inventory_db(&state.db).await)
}

async fn get_multicloud_control_plane(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(
        multicloud_control_plane_db(&state.db, client).await?,
    ))
}

async fn post_multicloud_sync(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(body): Json<CloudSyncRequest>,
) -> Result<Json<serde_json::Value>> {
    let result = crate::ecosystem::multicloud_sync::sync_inventory(&state.db, body).await?;
    Ok(ok_json(result))
}

async fn get_multicloud_sync_env(State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    let mut results = sync_from_env(&state.db).await?;
    for provider in ["aws", "azure", "gcp"] {
        if let Ok(Some(r)) = sync_from_proxy(&state.db, provider).await {
            results.push(r);
        }
    }
    Ok(ok_json(
        json!({ "synced": results.len(), "results": results }),
    ))
}

async fn get_multicloud_sync_live(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>> {
    let results = crate::ecosystem::multicloud_sync::sync_live_all(&state.db).await?;
    Ok(ok_json(
        json!({ "synced": results.len(), "results": results, "live": true }),
    ))
}

async fn get_migration_plan(Query(q): Query<MigrationPlanQuery>) -> Json<serde_json::Value> {
    ok_json(migration_plan(&q.source, &q.target))
}

async fn get_mirroring_manifest(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Query(q): Query<MirroringManifestQuery>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(
        mirroring_manifest(&q.namespace, client.as_ref()).await,
    ))
}

async fn get_load_balancer_pools(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(load_balancer_pools(client.as_ref()).await))
}

async fn get_latency_map() -> Json<serde_json::Value> {
    ok_json(latency_map())
}

async fn get_community_templates(State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(list_community_templates(&state.db).await?))
}

async fn post_community_template(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<CommunityTemplatePublishRequest>,
) -> Result<Json<serde_json::Value>> {
    let row = publish_community_template(&state.db, &claims.username, body).await?;
    Ok(ok_json(row))
}

async fn get_all_plugin_ratings(State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(all_plugin_ratings(&state.db).await?))
}

async fn get_plugin_ratings(
    State(state): State<AppState>,
    Path(plugin_id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(plugin_rating_summary(&state.db, &plugin_id).await?))
}

async fn post_plugin_rating(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(plugin_id): Path<String>,
    Json(body): Json<PluginRateRequest>,
) -> Result<Json<serde_json::Value>> {
    let summary = rate_plugin(&state.db, &plugin_id, &claims.username, body).await?;
    Ok(ok_json(summary))
}

async fn get_forecast_method() -> Json<serde_json::Value> {
    ok_json(forecast_method())
}

async fn get_lstm_forecast(State(state): State<AppState>) -> Json<serde_json::Value> {
    ok_json(crate::ecosystem::phase41_90::lstm_forecast(&state.metrics_service).await)
}

async fn get_autoscaling_advisor(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(
        autoscaling_advisor(&state.metrics_service, client).await?,
    ))
}

async fn get_federated_learning_status(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(federated_learning_status(&state.db).await?))
}

async fn get_edge_clusters(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(edge_cluster_registry(&state.db, client).await?))
}

async fn post_edge_cluster(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(body): Json<RegisterEdgeClusterRequest>,
) -> Result<Json<serde_json::Value>> {
    Ok(ok_json(register_edge_cluster(&state.db, body).await?))
}

async fn get_cost_attribution(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(cost_attribution(&state, client).await?))
}

async fn get_zero_trust_score(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
) -> Result<Json<serde_json::Value>> {
    let client = state
        .cluster_manager
        .get_client(cluster_opt(&cluster))
        .await
        .ok();
    Ok(ok_json(zero_trust_score(client.as_ref()).await?))
}
