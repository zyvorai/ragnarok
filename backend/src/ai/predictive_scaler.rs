// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::Result;
use crate::services::MetricsService;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingPrediction {
    pub vm_name: String,
    pub time_window: String,
    pub predicted_cpu_usage: f64,
    pub predicted_memory_usage: f64,
    pub current_allocation: ResourceAllocation,
    pub recommended_allocation: ResourceAllocation,
    pub confidence: f64,
    pub scaling_trigger_time: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceAllocation {
    pub cpu_cores: u32,
    pub memory_gi: f64,
}

pub struct PredictiveScaler {
    forecast_hours: u32,
    scale_up_threshold: f64,
    scale_down_threshold: f64,
}

impl PredictiveScaler {
    pub fn new() -> Self {
        Self {
            forecast_hours: 24,
            scale_up_threshold: 75.0,
            scale_down_threshold: 30.0,
        }
    }

    /// Predict future resource needs using real metrics.
    /// `current_cpu` and `current_memory_gi` are the VM's actual allocated resources.
    pub async fn predict_scaling_needs(
        &self,
        vm_name: &str,
        current_cpu: u32,
        current_memory_gi: f64,
        metrics_service: &MetricsService,
    ) -> Result<ScalingPrediction> {
        info!("AI predicting scaling needs for VM: {vm_name}");

        let metrics = metrics_service.get_vm_metrics(vm_name).await.ok();

        let (cpu_usage, mem_pct) = if let Some(m) = &metrics {
            let mp = if m.memory_total_bytes > 0 {
                (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
            } else {
                50.0
            };
            (m.cpu_usage_percent, mp)
        } else {
            (50.0, 50.0)
        };

        // Simple trend prediction based on current usage
        let predicted_cpu = self.predict_trend(cpu_usage);
        let predicted_memory = self.predict_trend(mem_pct);
        let current = ResourceAllocation {
            cpu_cores: current_cpu,
            memory_gi: current_memory_gi,
        };

        let recommended =
            self.calculate_recommended_allocation(&current, predicted_cpu, predicted_memory);

        let scaling_trigger_time = if recommended.cpu_cores != current.cpu_cores
            || recommended.memory_gi != current.memory_gi
        {
            Some(chrono::Utc::now() + chrono::Duration::hours(2))
        } else {
            None
        };

        // Confidence based on data availability
        let confidence = if metrics.is_some() { 82.0 } else { 50.0 };

        Ok(ScalingPrediction {
            vm_name: vm_name.to_string(),
            time_window: format!("Next {} hours", self.forecast_hours),
            predicted_cpu_usage: predicted_cpu,
            predicted_memory_usage: predicted_memory,
            current_allocation: current,
            recommended_allocation: recommended,
            confidence,
            scaling_trigger_time,
        })
    }

    fn predict_trend(&self, current: f64) -> f64 {
        // Simple trend: if usage is high, predict it stays high with slight increase
        let trend = if current > 70.0 {
            current * 1.1
        } else if current > 40.0 {
            current * 1.05
        } else {
            current
        };
        trend.clamp(0.0, 100.0)
    }

    fn calculate_recommended_allocation(
        &self,
        current: &ResourceAllocation,
        predicted_cpu: f64,
        predicted_memory: f64,
    ) -> ResourceAllocation {
        let mut recommended = current.clone();

        if predicted_cpu > self.scale_up_threshold {
            recommended.cpu_cores = (current.cpu_cores * 2).min(16);
        } else if predicted_cpu < self.scale_down_threshold {
            recommended.cpu_cores = (current.cpu_cores / 2).max(1);
        }

        if predicted_memory > self.scale_up_threshold {
            recommended.memory_gi = (current.memory_gi * 2.0).min(64.0);
        } else if predicted_memory < self.scale_down_threshold {
            recommended.memory_gi = (current.memory_gi / 2.0).max(1.0);
        }

        recommended
    }

    /// Get scaling plan for all VMs in the cluster (parallelized)
    /// Generate scaling predictions for multiple VMs.
    /// Each tuple is (vm_name, current_cpu, current_memory_gi).
    pub async fn get_cluster_scaling_plan(
        &self,
        vms: &[(String, u32, f64)],
        metrics_service: &MetricsService,
    ) -> Result<Vec<ScalingPrediction>> {
        info!(
            "Generating cluster-wide scaling plan for {} VMs",
            vms.len()
        );

        let futures: Vec<_> = vms
            .iter()
            .map(|(name, cpu, mem)| self.predict_scaling_needs(name, *cpu, *mem, metrics_service))
            .collect();

        let results = futures_util::future::join_all(futures).await;
        let predictions: Vec<_> = results.into_iter().filter_map(|r| r.ok()).collect();

        Ok(predictions)
    }
}

impl Default for PredictiveScaler {
    fn default() -> Self {
        Self::new()
    }
}
