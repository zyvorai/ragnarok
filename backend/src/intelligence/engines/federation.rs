// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Multi-cluster intelligence aggregation.

use crate::db::DbPool;
use crate::error::Result;
use crate::intelligence::types::{
    ExplainableRecommendation, FederationClusterSummary, FederationSummary, IntelligenceLabel,
    RollbackSafety, SuggestedAction,
};
use crate::namespace_scope::NamespaceScope;
use crate::services::incident_service::IncidentService;
use crate::services::metrics_service::MetricsService;

#[derive(sqlx::FromRow)]
struct ClusterRow {
    id: String,
    name: String,
}

pub struct FederationEngine;

impl FederationEngine {
    pub async fn summary(
        db: &DbPool,
        metrics: &MetricsService,
        incident_service: &IncidentService,
    ) -> Result<FederationSummary> {
        let registered: Vec<ClusterRow> =
            sqlx::query_as("SELECT id, name FROM clusters ORDER BY name")
                .fetch_all(db)
                .await
                .unwrap_or_default();

        let mut summaries = Vec::new();

        for c in registered {
            let cluster_id = Some(c.id.as_str());
            let cluster_metrics = match metrics.get_cluster_metrics().await {
                Ok(m) => m,
                Err(_) => continue,
            };
            let incidents = incident_service
                .detect_incidents(cluster_id, NamespaceScope::ClusterWide)
                .await
                .map(|r| r.active_incidents.len())
                .unwrap_or(0);

            summaries.push(FederationClusterSummary {
                cluster_id: c.id,
                cluster_name: c.name,
                active_incidents: incidents,
                total_vms: cluster_metrics.total_vms,
                cpu_usage_percent: cluster_metrics.cpu_usage_percent,
                memory_usage_percent: cluster_metrics.memory_usage_percent,
            });
        }

        let total_incidents: usize = summaries.iter().map(|s| s.active_incidents).sum();
        let recommendations = if total_incidents > 0 {
            vec![ExplainableRecommendation {
                title: "Active incidents across federation".to_string(),
                why: format!("{} cluster(s) report active incidents", total_incidents),
                confidence: 0.9,
                evidence: vec![],
                impact: "Review Incidents war room".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![SuggestedAction {
                    action_type: "open_incidents".to_string(),
                    description: "Open incidents dashboard".to_string(),
                    params: serde_json::json!({}),
                }],
                label: IntelligenceLabel::Correlated,
            }]
        } else {
            vec![]
        };

        Ok(FederationSummary {
            clusters: summaries,
            recommendations,
        })
    }
}
