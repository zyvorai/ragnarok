// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Cluster capacity forecasting.

use crate::error::Result;
use crate::intelligence::types::{
    ClusterIntelligenceForecast, EvidenceRef, ExplainableRecommendation, IntelligenceLabel,
    RollbackSafety, SuggestedAction,
};
use crate::services::metrics_service::{CapacityForecast, MetricsService};
use chrono::Utc;

pub struct ForecastEngine;

impl ForecastEngine {
    pub async fn forecast_cluster(metrics: &MetricsService) -> Result<ClusterIntelligenceForecast> {
        let base = metrics.get_capacity_forecast("").await?;
        Self::from_capacity_forecast(&base)
    }

    pub fn from_capacity_forecast(base: &CapacityForecast) -> Result<ClusterIntelligenceForecast> {
        let cpu_hours = base.cpu_exhaustion_days.map(|d| d as f64 * 24.0);
        let mem_hours = base.memory_exhaustion_days.map(|d| d as f64 * 24.0);

        let mut drivers = Vec::new();
        if let Some(h) = cpu_hours {
            if h < 168.0 {
                drivers.push(format!("CPU exhaustion projected in {:.0} hours", h));
            }
        }
        if let Some(h) = mem_hours {
            if h < 168.0 {
                drivers.push(format!("Memory exhaustion projected in {:.0} hours", h));
            }
        }
        if drivers.is_empty() {
            drivers.push("Cluster utilization within normal growth bounds".to_string());
        }

        let confidence = if base.cpu_usage_percent > 70.0 || base.memory_usage_percent > 70.0 {
            0.82
        } else {
            0.65
        };

        let mut recommendations = Vec::new();
        for rec in &base.recommendations {
            recommendations.push(ExplainableRecommendation {
                title: rec.clone(),
                why: "Derived from cluster capacity extrapolation".to_string(),
                confidence,
                evidence: vec![EvidenceRef {
                    kind: "forecast".to_string(),
                    label: "Capacity model".to_string(),
                    detail: serde_json::json!({
                        "cpu_usage_percent": base.cpu_usage_percent,
                        "memory_usage_percent": base.memory_usage_percent,
                        "cpu_exhaustion_days": base.cpu_exhaustion_days,
                        "memory_exhaustion_days": base.memory_exhaustion_days,
                    }),
                }],
                impact: "Cluster-wide capacity planning".to_string(),
                rollback_safety: RollbackSafety::Safe,
                actions: vec![SuggestedAction {
                    action_type: "plan_capacity".to_string(),
                    description: rec.clone(),
                    params: serde_json::json!({}),
                }],
                label: IntelligenceLabel::Heuristic,
            });
        }

        Ok(ClusterIntelligenceForecast {
            cpu_exhaustion_hours: cpu_hours,
            memory_exhaustion_hours: mem_hours,
            storage_exhaustion_hours: None,
            confidence,
            drivers,
            recommendations,
            timestamp: Utc::now(),
        })
    }
}
