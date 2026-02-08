use crate::error::{AppError, Result};
use crate::models::{VmMetrics, ClusterMetrics};
use reqwest::Client;
use serde::Deserialize;
use tracing::{info, warn};

#[derive(Deserialize)]
struct PrometheusResponse {
    data: PrometheusData,
}

#[derive(Deserialize)]
struct PrometheusData {
    result: Vec<PrometheusResult>,
}

#[derive(Deserialize)]
struct PrometheusResult {
    value: (f64, String),
}

pub struct MetricsService {
    prometheus_url: String,
    client: Client,
}

impl MetricsService {
    pub fn new(prometheus_url: String) -> Self {
        Self {
            prometheus_url,
            client: Client::new(),
        }
    }

    pub async fn get_vm_metrics(&self, vm_id: &str) -> Result<VmMetrics> {
        info!("Fetching metrics for VM: {}", vm_id);

        // TODO: Implement actual Prometheus queries
        // For now, return mock data
        warn!("Using mock metrics data - implement Prometheus integration");

        Ok(VmMetrics {
            vm_id: vm_id.to_string(),
            cpu_usage_percent: 45.2,
            memory_usage_bytes: 3_221_225_472,
            memory_total_bytes: 4_294_967_296,
            disk_read_bytes: 1_048_576_000,
            disk_write_bytes: 524_288_000,
            network_rx_bytes: 104_857_600,
            network_tx_bytes: 52_428_800,
            timestamp: chrono::Utc::now(),
        })
    }

    pub async fn get_cluster_metrics(&self) -> Result<ClusterMetrics> {
        info!("Fetching cluster-wide metrics");

        // TODO: Implement actual Prometheus queries
        warn!("Using mock cluster metrics - implement Prometheus integration");

        Ok(ClusterMetrics {
            total_vms: 15,
            running_vms: 12,
            total_cpu_cores: 64,
            total_memory_gb: 256,
            cpu_usage_percent: 42.5,
            memory_usage_percent: 67.8,
            timestamp: chrono::Utc::now(),
        })
    }

    async fn query_prometheus(&self, query: &str) -> Result<f64> {
        let url = format!("{}/api/v1/query", self.prometheus_url);

        let response = self.client
            .get(&url)
            .query(&[("query", query)])
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("Prometheus query failed: {}", e)))?;

        let prom_response: PrometheusResponse = response
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("Failed to parse Prometheus response: {}", e)))?;

        prom_response
            .data
            .result
            .first()
            .and_then(|r| r.value.1.parse().ok())
            .ok_or_else(|| AppError::Internal("No metrics data available".to_string()))
    }
}
