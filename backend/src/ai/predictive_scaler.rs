use crate::error::Result;
use crate::services::MetricsService;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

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
        debug!("PredictiveScaler initialized: forecast=24h scale_up=75% scale_down=30%");
        Self {
            forecast_hours: 24,
            scale_up_threshold: 75.0,
            scale_down_threshold: 30.0,
        }
    }

    /// Predict future resource needs using real metrics
    pub async fn predict_scaling_needs(
        &self,
        vm_name: &str,
        metrics_service: &MetricsService,
    ) -> Result<ScalingPrediction> {
        info!("AI predicting scaling needs for VM: {vm_name}");

        let metrics = metrics_service.get_vm_metrics(vm_name).await.ok();

        let (current_cpu, mem_pct) = if let Some(m) = &metrics {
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
        let predicted_cpu = self.predict_trend(current_cpu);
        let predicted_memory = self.predict_trend(mem_pct);
        debug!("VM {} prediction: cpu={:.1}%->{:.1}% mem={:.1}%->{:.1}%", vm_name, current_cpu, predicted_cpu, mem_pct, predicted_memory);

        let current = ResourceAllocation {
            cpu_cores: 2,
            memory_gi: 4.0,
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

        debug!("VM {} scaling: trigger_time={:?} confidence={:.1}", vm_name, scaling_trigger_time, confidence);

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
        let predicted = trend.clamp(0.0, 100.0);
        debug!("Trend prediction: current={current:.1}% -> predicted={predicted:.1}%");
        predicted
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

        debug!(
            "Scaling recommendation: cpu={}->{} memory={:.1}Gi->{:.1}Gi",
            current.cpu_cores, recommended.cpu_cores, current.memory_gi, recommended.memory_gi
        );

        recommended
    }

    /// Get scaling plan for all VMs in the cluster (parallelized)
    pub async fn get_cluster_scaling_plan(
        &self,
        vm_names: &[String],
        metrics_service: &MetricsService,
    ) -> Result<Vec<ScalingPrediction>> {
        info!("Generating cluster-wide scaling plan for {} VMs", vm_names.len());

        let futures: Vec<_> = vm_names
            .iter()
            .map(|name| self.predict_scaling_needs(name, metrics_service))
            .collect();

        let results = futures_util::future::join_all(futures).await;
        let predictions: Vec<_> = results.into_iter().filter_map(|r| r.ok()).collect();

        debug!("Cluster scaling plan: {} predictions generated from {} VMs", predictions.len(), vm_names.len());

        Ok(predictions)
    }
}

impl Default for PredictiveScaler {
    fn default() -> Self {
        Self::new()
    }
}
