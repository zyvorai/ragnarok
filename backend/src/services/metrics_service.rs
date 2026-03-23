use crate::error::{AppError, Result};
use crate::models::{ClusterMetrics, VmMetrics};
use reqwest::Client;
use serde::Deserialize;
use tracing::warn;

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
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .connect_timeout(std::time::Duration::from_secs(3))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            prometheus_url,
            client,
        }
    }

    /// Sanitize a VM identifier for safe use in PromQL label matchers.
    /// Only allows alphanumeric, hyphens, underscores, and dots.
    fn sanitize_promql_label(value: &str) -> String {
        let sanitized: String = value
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
            .collect();
        if sanitized != value {
            tracing::debug!("PromQL label sanitized: '{}' -> '{}'", value, sanitized);
        }
        sanitized
    }

    pub async fn get_vm_metrics(&self, vm_id: &str) -> Result<VmMetrics> {
        let safe_id = Self::sanitize_promql_label(vm_id);

        // Fetch real metrics from Prometheus, tracking if any fallback to estimated values
        let mut is_estimated = false;

        let cpu_usage = self
            .query_prometheus_safe(&format!(
                "rate(kubevirt_vmi_vcpu_seconds{{name=\"{}\"}}[5m]) * 100",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                45.2
            });

        let memory_usage = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_memory_actual_balloon_bytes{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                3_221_225_472.0
            }) as u64;

        let memory_total = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_memory_available_bytes{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                4_294_967_296.0
            }) as u64;

        let disk_read = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_storage_read_traffic_bytes_total{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                1_048_576_000.0
            }) as u64;

        let disk_write = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_storage_write_traffic_bytes_total{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                524_288_000.0
            }) as u64;

        let network_rx = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_network_receive_bytes_total{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                104_857_600.0
            }) as u64;

        let network_tx = self
            .query_prometheus_safe(&format!(
                "kubevirt_vmi_network_transmit_bytes_total{{name=\"{}\"}}",
                safe_id
            ))
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                52_428_800.0
            }) as u64;

        Ok(VmMetrics {
            vm_id: vm_id.to_string(),
            cpu_usage_percent: cpu_usage,
            memory_usage_bytes: memory_usage,
            memory_total_bytes: memory_total,
            disk_read_bytes: disk_read,
            disk_write_bytes: disk_write,
            network_rx_bytes: network_rx,
            network_tx_bytes: network_tx,
            timestamp: chrono::Utc::now(),
            is_estimated,
        })
    }

    pub async fn get_cluster_metrics(&self) -> Result<ClusterMetrics> {
        let mut is_estimated = false;

        let total_vms = self
            .query_prometheus_safe("count(kubevirt_vmi_info)")
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                15.0
            }) as usize;

        let running_vms = self
            .query_prometheus_safe("count(kubevirt_vmi_phase{phase='Running'})")
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                12.0
            }) as usize;

        let total_cpu_cores = self
            .query_prometheus_safe("sum(kube_node_status_capacity{resource='cpu'})")
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                64.0
            }) as u32;

        let total_memory_gb = self
            .query_prometheus_safe(
                "sum(kube_node_status_capacity{resource='memory'}) / 1024 / 1024 / 1024",
            )
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                256.0
            }) as u32;

        let cpu_usage = self
            .query_prometheus_safe("avg(rate(node_cpu_seconds_total{mode!='idle'}[5m])) * 100")
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                42.5
            });

        let memory_usage = self
            .query_prometheus_safe(
                "(1 - sum(node_memory_MemAvailable_bytes) / sum(node_memory_MemTotal_bytes)) * 100",
            )
            .await
            .unwrap_or_else(|| {
                is_estimated = true;
                67.8
            });

        Ok(ClusterMetrics {
            total_vms,
            running_vms,
            total_cpu_cores,
            total_memory_gb,
            cpu_usage_percent: cpu_usage,
            memory_usage_percent: memory_usage,
            timestamp: chrono::Utc::now(),
            is_estimated,
        })
    }

    async fn query_prometheus(&self, query: &str) -> Result<f64> {
        let url = format!("{}/api/v1/query", self.prometheus_url);

        let response = self
            .client
            .get(&url)
            .query(&[("query", query)])
            .send()
            .await
            .map_err(|e| {
                warn!("Prometheus HTTP request failed: {}", e);
                AppError::Internal(format!("Prometheus query failed: {}", e))
            })?;

        let prom_response: PrometheusResponse = response.json().await.map_err(|e| {
            warn!("Failed to parse Prometheus response: {}", e);
            AppError::Internal(format!("Failed to parse Prometheus response: {}", e))
        })?;

        let value = prom_response
            .data
            .result
            .first()
            .and_then(|r| r.value.1.parse().ok())
            .ok_or_else(|| AppError::Internal("No metrics data available".to_string()))?;

        Ok(value)
    }

    /// Safe version of query_prometheus that returns None on error instead of failing
    async fn query_prometheus_safe(&self, query: &str) -> Option<f64> {
        match self.query_prometheus(query).await {
            Ok(value) => Some(value),
            Err(e) => {
                warn!(
                    "Prometheus query failed (using mock data): {} - Query: {}",
                    e, query
                );
                None
            }
        }
    }
}
