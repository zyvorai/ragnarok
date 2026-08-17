// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::{AppError, Result};
use crate::models::{ClusterMetrics, VmMetrics};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityForecast {
    pub cpu_total_cores: u32,
    pub cpu_used_cores: f64,
    pub cpu_usage_percent: f64,
    pub cpu_exhaustion_days: Option<u32>,
    pub memory_total_gb: u32,
    pub memory_used_gb: f64,
    pub memory_usage_percent: f64,
    pub memory_exhaustion_days: Option<u32>,
    pub vm_count: usize,
    pub vm_growth_rate_per_day: f64,
    pub recommendations: Vec<String>,
    pub timestamp: DateTime<Utc>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromInstantSample {
    pub metric: std::collections::HashMap<String, String>,
    pub value: f64,
}

#[derive(Deserialize)]
struct PromInstantResponse {
    data: PromInstantData,
}

#[derive(Deserialize)]
struct PromInstantData {
    #[serde(default)]
    result: Vec<PromInstantResultRow>,
}

#[derive(Deserialize)]
struct PromInstantResultRow {
    metric: std::collections::HashMap<String, String>,
    value: (f64, String),
}

/// K8s metrics API types
#[derive(Deserialize)]
struct NodeMetricsList {
    items: Vec<NodeMetrics>,
}

#[derive(Deserialize)]
struct NodeMetrics {
    usage: NodeUsage,
}

#[derive(Deserialize)]
struct NodeUsage {
    cpu: String,
    memory: String,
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

    /// Validate a VM identifier for safe use in PromQL label matchers.
    /// Only allows alphanumeric, hyphens, underscores, and dots (strict allowlist).
    /// Rejects invalid values instead of silently stripping characters.
    pub fn validate_promql_label(value: &str) -> Result<&str> {
        use std::sync::OnceLock;
        static LABEL_RE: OnceLock<regex::Regex> = OnceLock::new();
        let re = LABEL_RE.get_or_init(|| {
            regex::Regex::new(r"^[a-zA-Z0-9][a-zA-Z0-9\-_.]{0,252}$")
                .expect("static regex is valid")
        });

        if !re.is_match(value) {
            tracing::warn!("PromQL label rejected: '{}'", value);
            return Err(AppError::ValidationError(format!(
                "Invalid identifier '{}': must be 1-253 chars, start with alphanumeric, contain only [a-zA-Z0-9._-]",
                value
            )));
        }
        Ok(value)
    }

    /// Check if Prometheus is reachable (cached per request via quick connect test)
    pub async fn prometheus_available(&self) -> bool {
        self.client
            .get(format!("{}/api/v1/status/buildinfo", self.prometheus_url))
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
            .is_ok()
    }

    /// Get real cluster metrics from the Kubernetes metrics API
    async fn get_cluster_metrics_from_k8s(&self) -> Result<ClusterMetrics> {
        let kube_client = crate::kube::create_client().await?;

        // Get VM counts from KubeVirt API
        let vms: kube::Api<crate::kube::virt::VirtualMachine> = kube::Api::all(kube_client.clone());
        let vm_list = vms
            .list(&Default::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list VMs: {}", e)))?;

        let total_vms = vm_list.items.len();
        let running_vms = vm_list
            .items
            .iter()
            .filter(|vm| {
                vm.status
                    .as_ref()
                    .and_then(|s| s.ready.as_ref())
                    .copied()
                    .unwrap_or(false)
            })
            .count();

        // Get node capacity from K8s API
        let nodes: kube::Api<k8s_openapi::api::core::v1::Node> =
            kube::Api::all(kube_client.clone());
        let node_list = nodes
            .list(&Default::default())
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list nodes: {}", e)))?;

        let mut total_cpu_cores: u32 = 0;
        let mut total_memory_bytes: u64 = 0;
        for node in &node_list.items {
            if let Some(capacity) = node.status.as_ref().and_then(|s| s.capacity.as_ref()) {
                if let Some(cpu) = capacity.get("cpu") {
                    total_cpu_cores += parse_k8s_cpu(&cpu.0);
                }
                if let Some(mem) = capacity.get("memory") {
                    total_memory_bytes += parse_k8s_memory(&mem.0);
                }
            }
        }
        let total_memory_gb = (total_memory_bytes / 1_073_741_824) as u32;

        // Get node usage from metrics API
        let (cpu_usage, memory_usage) = self
            .get_node_usage_from_metrics_api(&kube_client, total_cpu_cores, total_memory_bytes)
            .await;

        Ok(ClusterMetrics {
            total_vms,
            running_vms,
            total_cpu_cores,
            total_memory_gb,
            cpu_usage_percent: cpu_usage,
            memory_usage_percent: memory_usage,
            timestamp: chrono::Utc::now(),
            is_estimated: true,
        })
    }

    /// Get CPU/memory usage from K8s metrics-server API
    async fn get_node_usage_from_metrics_api(
        &self,
        kube_client: &kube::Client,
        total_cpu_cores: u32,
        total_memory_bytes: u64,
    ) -> (f64, f64) {
        let request = http::Request::builder()
            .uri("/apis/metrics.k8s.io/v1beta1/nodes")
            .body(Default::default())
            .unwrap();

        match kube_client.request::<NodeMetricsList>(request).await {
            Ok(metrics_list) => {
                let mut total_cpu_nano: u64 = 0;
                let mut total_mem_used: u64 = 0;

                for node in &metrics_list.items {
                    total_cpu_nano += parse_k8s_cpu_nano(&node.usage.cpu);
                    total_mem_used += parse_k8s_memory(&node.usage.memory);
                }

                let cpu_usage = if total_cpu_cores > 0 {
                    (total_cpu_nano as f64 / (total_cpu_cores as f64 * 1_000_000_000.0)) * 100.0
                } else {
                    0.0
                };
                let memory_usage = if total_memory_bytes > 0 {
                    (total_mem_used as f64 / total_memory_bytes as f64) * 100.0
                } else {
                    0.0
                };

                (cpu_usage, memory_usage)
            }
            Err(e) => {
                warn!("Failed to get node metrics from metrics-server: {}", e);
                (0.0, 0.0)
            }
        }
    }

    /// Get real VM metrics from the Kubernetes metrics API
    async fn get_vm_metrics_from_k8s(&self, vm_id: &str) -> Result<VmMetrics> {
        let kube_client = crate::kube::create_client().await?;

        // Try to find the virt-launcher pod for this VM
        // Use default namespace scoping for pod lookup to avoid cross-namespace leaks
        let default_ns =
            std::env::var("DEFAULT_NAMESPACE").unwrap_or_else(|_| "default".to_string());
        let pods: kube::Api<k8s_openapi::api::core::v1::Pod> =
            kube::Api::namespaced(kube_client.clone(), &default_ns);
        let lp = kube::api::ListParams::default().labels(&format!("kubevirt.io/domain={}", vm_id));
        let pod_list = pods.list(&lp).await.map_err(|e| {
            AppError::Internal(format!("Failed to list pods for VM {}: {}", vm_id, e))
        })?;

        let (cpu_usage, memory_usage, memory_total) = if let Some(pod) = pod_list.items.first() {
            let pod_name = pod.metadata.name.as_deref().unwrap_or("");
            let pod_ns = pod.metadata.namespace.as_deref().unwrap_or("default");

            // Get pod metrics from metrics-server
            let uri = format!(
                "/apis/metrics.k8s.io/v1beta1/namespaces/{}/pods/{}",
                pod_ns, pod_name
            );
            let request = http::Request::builder()
                .uri(&uri)
                .body(Default::default())
                .unwrap();

            match kube_client.request::<PodMetrics>(request).await {
                Ok(pod_metrics) => {
                    let mut cpu_nano: u64 = 0;
                    let mut mem_bytes: u64 = 0;
                    for container in &pod_metrics.containers {
                        cpu_nano += parse_k8s_cpu_nano(&container.usage.cpu);
                        mem_bytes += parse_k8s_memory(&container.usage.memory);
                    }
                    // Memory limit from pod spec (first container); fall back to observed usage.
                    let mem_limit = pod
                        .spec
                        .as_ref()
                        .and_then(|s| s.containers.first())
                        .and_then(|c| c.resources.as_ref())
                        .and_then(|r| r.limits.as_ref())
                        .and_then(|l| l.get("memory"))
                        .map(|m| parse_k8s_memory(&m.0))
                        .unwrap_or(mem_bytes.max(1) * 2);

                    let cpu_cores_used = cpu_nano as f64 / 1_000_000_000.0;
                    let allocated = pod_allocated_cpu_cores(pod).max(1e-9);
                    // Usage vs sum of container CPU limits (else requests): true utilization %.
                    let cpu_pct = (cpu_cores_used / allocated * 100.0).clamp(0.0, 10_000.0);
                    (cpu_pct, mem_bytes, mem_limit)
                }
                Err(e) => {
                    warn!("Failed to get pod metrics for VM {}: {}", vm_id, e);
                    (0.0, 0, 0)
                }
            }
        } else {
            (0.0, 0, 0)
        };

        Ok(VmMetrics {
            vm_id: vm_id.to_string(),
            cpu_usage_percent: cpu_usage,
            memory_usage_bytes: memory_usage,
            memory_total_bytes: memory_total,
            disk_read_bytes: 0,
            disk_write_bytes: 0,
            network_rx_bytes: 0,
            network_tx_bytes: 0,
            timestamp: chrono::Utc::now(),
            is_estimated: true,
        })
    }

    pub async fn get_vm_metrics(&self, vm_id: &str) -> Result<VmMetrics> {
        let safe_id = Self::validate_promql_label(vm_id)?;

        // Try Prometheus first
        if self.prometheus_available().await {
            let mut is_estimated = false;

            let cpu_usage = self
                .query_prometheus_safe(&format!(
                    "rate(kubevirt_vmi_vcpu_seconds{{name=\"{}\"}}[5m]) * 100",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                });

            let memory_usage = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_memory_actual_balloon_bytes{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            let memory_total = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_memory_available_bytes{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            let disk_read = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_storage_read_traffic_bytes_total{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            let disk_write = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_storage_write_traffic_bytes_total{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            let network_rx = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_network_receive_bytes_total{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            let network_tx = self
                .query_prometheus_safe(&format!(
                    "kubevirt_vmi_network_transmit_bytes_total{{name=\"{}\"}}",
                    safe_id
                ))
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u64;

            return Ok(VmMetrics {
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
            });
        }

        // Fallback: use K8s metrics-server API
        info!("Prometheus unavailable, using K8s metrics-server for VM metrics");
        self.get_vm_metrics_from_k8s(vm_id).await
    }

    pub async fn get_cluster_metrics(&self) -> Result<ClusterMetrics> {
        // Try Prometheus first
        if self.prometheus_available().await {
            let mut is_estimated = false;

            let total_vms = self
                .query_prometheus_safe("count(kubevirt_vmi_info)")
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as usize;

            let running_vms = self
                .query_prometheus_safe("count(kubevirt_vmi_phase{phase='Running'})")
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as usize;

            let total_cpu_cores = self
                .query_prometheus_safe("sum(kube_node_status_capacity{resource='cpu'})")
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u32;

            let total_memory_gb = self
                .query_prometheus_safe(
                    "sum(kube_node_status_capacity{resource='memory'}) / 1024 / 1024 / 1024",
                )
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                }) as u32;

            let cpu_usage = self
                .query_prometheus_safe("avg(rate(node_cpu_seconds_total{mode!='idle'}[5m])) * 100")
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                });

            let memory_usage = self
                .query_prometheus_safe(
                    "(1 - sum(node_memory_MemAvailable_bytes) / sum(node_memory_MemTotal_bytes)) * 100",
                )
                .await
                .unwrap_or_else(|| {
                    is_estimated = true;
                    0.0 // Unavailable — no fake data
                });

            return Ok(ClusterMetrics {
                total_vms,
                running_vms,
                total_cpu_cores,
                total_memory_gb,
                cpu_usage_percent: cpu_usage,
                memory_usage_percent: memory_usage,
                timestamp: chrono::Utc::now(),
                is_estimated,
            });
        }

        // Fallback: use K8s API directly
        info!("Prometheus unavailable, using K8s API for cluster metrics");
        self.get_cluster_metrics_from_k8s().await
    }

    pub async fn get_capacity_forecast(&self, namespace: &str) -> Result<CapacityForecast> {
        // Reuse existing cluster metrics logic
        let cluster = self.get_cluster_metrics().await?;

        let cpu_used_cores = cluster.cpu_usage_percent / 100.0 * cluster.total_cpu_cores as f64;
        let memory_used_gb = cluster.memory_usage_percent / 100.0 * cluster.total_memory_gb as f64;

        // Estimate growth rate: 2% daily if usage > 50%, 1% otherwise
        let cpu_growth_rate = if cluster.cpu_usage_percent > 50.0 {
            0.02
        } else {
            0.01
        };
        let mem_growth_rate = if cluster.memory_usage_percent > 50.0 {
            0.02
        } else {
            0.01
        };

        // Calculate days until exhaustion via linear extrapolation
        let cpu_exhaustion_days = if cpu_used_cores > 0.0 {
            let remaining = cluster.total_cpu_cores as f64 - cpu_used_cores;
            let daily_growth = cpu_used_cores * cpu_growth_rate;
            if daily_growth > 0.0 {
                Some((remaining / daily_growth).max(0.0) as u32)
            } else {
                None
            }
        } else {
            None
        };

        let memory_exhaustion_days = if memory_used_gb > 0.0 {
            let remaining = cluster.total_memory_gb as f64 - memory_used_gb;
            let daily_growth = memory_used_gb * mem_growth_rate;
            if daily_growth > 0.0 {
                Some((remaining / daily_growth).max(0.0) as u32)
            } else {
                None
            }
        } else {
            None
        };

        // VM growth rate (simple estimate based on current count)
        let vm_growth_rate_per_day = if cluster.total_vms > 0 {
            cluster.total_vms as f64 * 0.01
        } else {
            0.0
        };

        // Generate recommendations
        let mut recommendations = Vec::new();

        // Check for imminent exhaustion first
        for d in [cpu_exhaustion_days, memory_exhaustion_days]
            .into_iter()
            .flatten()
        {
            if d < 7 {
                recommendations.push("URGENT: Resource exhaustion imminent".to_string());
                break;
            }
        }
        for d in [cpu_exhaustion_days, memory_exhaustion_days]
            .into_iter()
            .flatten()
        {
            if (7..30).contains(&d) {
                recommendations.push("Plan capacity expansion within 30 days".to_string());
                break;
            }
        }

        if cluster.cpu_usage_percent > 80.0 {
            recommendations.push("Consider adding compute nodes".to_string());
        }
        if cluster.memory_usage_percent > 80.0 {
            recommendations.push("Consider adding memory nodes".to_string());
        }
        if cluster.cpu_usage_percent < 30.0 && cluster.memory_usage_percent < 30.0 {
            recommendations.push("Cluster is underutilized, consider consolidation".to_string());
        }

        let _ = namespace; // namespace reserved for future per-namespace scoping

        Ok(CapacityForecast {
            cpu_total_cores: cluster.total_cpu_cores,
            cpu_used_cores,
            cpu_usage_percent: cluster.cpu_usage_percent,
            cpu_exhaustion_days,
            memory_total_gb: cluster.total_memory_gb,
            memory_used_gb,
            memory_usage_percent: cluster.memory_usage_percent,
            memory_exhaustion_days,
            vm_count: cluster.total_vms,
            vm_growth_rate_per_day,
            recommendations,
            timestamp: chrono::Utc::now(),
        })
    }

    /// Range query returning hourly average samples (for LSTM hybrid forecast).
    pub async fn query_range_average(&self, query: &str, hours: u32) -> Option<Vec<f64>> {
        let end = chrono::Utc::now().timestamp();
        let start = end - (hours as i64 * 3600);
        let url = format!("{}/api/v1/query_range", self.prometheus_url);
        let step = if hours > 72 { "3600" } else { "900" };
        let response = self
            .client
            .get(&url)
            .query(&[
                ("query", query),
                ("start", &start.to_string()),
                ("end", &end.to_string()),
                ("step", step),
            ])
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        #[derive(Deserialize)]
        struct RangeResponse {
            data: RangeData,
        }
        #[derive(Deserialize)]
        struct RangeData {
            result: Vec<RangeResult>,
        }
        #[derive(Deserialize)]
        struct RangeResult {
            values: Vec<(f64, String)>,
        }
        let parsed: RangeResponse = response.json().await.ok()?;
        let mut out = Vec::new();
        for series in parsed.data.result {
            for (_, v) in series.values {
                if let Ok(n) = v.parse::<f64>() {
                    out.push(n);
                }
            }
            if !out.is_empty() {
                break;
            }
        }
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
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
                    "Prometheus query failed (using zero fallback): {} - Query: {}",
                    e, query
                );
                None
            }
        }
    }

    /// Instant query returning labeled series (for network observability dashboards).
    pub async fn query_instant_vector(&self, query: &str) -> Result<Vec<PromInstantSample>> {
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

        let prom_response: PromInstantResponse = response.json().await.map_err(|e| {
            warn!("Failed to parse Prometheus response: {}", e);
            AppError::Internal(format!("Failed to parse Prometheus response: {}", e))
        })?;

        let mut out = Vec::new();
        for r in prom_response.data.result {
            if let Ok(v) = r.value.1.parse::<f64>() {
                out.push(PromInstantSample {
                    metric: r.metric,
                    value: v,
                });
            }
        }
        Ok(out)
    }
}

/// Parse a Kubernetes CPU quantity string to fractional cores (`"2"`, `"500m"`, `"1000000000n"`).
fn parse_k8s_cpu_quantity_to_cores(s: &str) -> f64 {
    if let Some(nanos) = s.strip_suffix('n') {
        nanos.parse::<f64>().unwrap_or(0.0) / 1_000_000_000.0
    } else if let Some(millis) = s.strip_suffix('m') {
        millis.parse::<f64>().unwrap_or(0.0) / 1000.0
    } else {
        s.parse::<f64>().unwrap_or(0.0)
    }
}

/// Sum allocated CPU per container: use `limits.cpu` when set, otherwise `requests.cpu`.
fn pod_allocated_cpu_cores(pod: &k8s_openapi::api::core::v1::Pod) -> f64 {
    let Some(spec) = pod.spec.as_ref() else {
        return 0.0;
    };
    let mut total = 0.0;
    for c in &spec.containers {
        let mut got = false;
        if let Some(r) = c.resources.as_ref() {
            if let Some(q) = r.limits.as_ref().and_then(|l| l.get("cpu")) {
                total += parse_k8s_cpu_quantity_to_cores(&q.0);
                got = true;
            }
            if !got {
                if let Some(q) = r.requests.as_ref().and_then(|req| req.get("cpu")) {
                    total += parse_k8s_cpu_quantity_to_cores(&q.0);
                }
            }
        }
    }
    total
}

/// Parse K8s CPU quantity to whole cores (e.g., "8" -> 8, "500m" -> 1)
fn parse_k8s_cpu(s: &str) -> u32 {
    if s.ends_with('m') {
        let millis: u32 = s.trim_end_matches('m').parse().unwrap_or(0);
        millis.div_ceil(1000) // Round up: 500m -> 1
    } else if s.ends_with('n') {
        let nanos: u64 = s.trim_end_matches('n').parse().unwrap_or(0);
        nanos.div_ceil(1_000_000_000) as u32
    } else {
        s.parse::<u32>().unwrap_or(0)
    }
}

/// Parse K8s CPU quantity to nanocores (e.g., "4441m" -> 4441000000, "100n" -> 100)
fn parse_k8s_cpu_nano(s: &str) -> u64 {
    if let Some(nanos) = s.strip_suffix('n') {
        nanos.parse::<u64>().unwrap_or(0)
    } else if let Some(millis) = s.strip_suffix('m') {
        millis.parse::<u64>().unwrap_or(0) * 1_000_000
    } else {
        s.parse::<u64>().unwrap_or(0) * 1_000_000_000
    }
}

/// Parse K8s memory quantity to bytes (e.g., "15969216Ki" -> bytes)
fn parse_k8s_memory(s: &str) -> u64 {
    if let Some(ki) = s.strip_suffix("Ki") {
        ki.parse::<u64>().unwrap_or(0) * 1024
    } else if let Some(mi) = s.strip_suffix("Mi") {
        mi.parse::<u64>().unwrap_or(0) * 1024 * 1024
    } else if let Some(gi) = s.strip_suffix("Gi") {
        gi.parse::<u64>().unwrap_or(0) * 1024 * 1024 * 1024
    } else if let Some(k) = s.strip_suffix('K') {
        k.parse::<u64>().unwrap_or(0) * 1000
    } else if let Some(m) = s.strip_suffix('M') {
        m.parse::<u64>().unwrap_or(0) * 1_000_000
    } else if let Some(g) = s.strip_suffix('G') {
        g.parse::<u64>().unwrap_or(0) * 1_000_000_000
    } else {
        s.parse::<u64>().unwrap_or(0)
    }
}

/// Pod metrics from metrics-server
#[derive(Deserialize)]
struct PodMetrics {
    containers: Vec<ContainerMetrics>,
}

#[derive(Deserialize)]
struct ContainerMetrics {
    usage: ContainerUsage,
}

#[derive(Deserialize)]
struct ContainerUsage {
    cpu: String,
    memory: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cpu_quantity_whole_and_milli_and_nano() {
        assert!((parse_k8s_cpu_quantity_to_cores("2") - 2.0).abs() < 1e-9);
        assert!((parse_k8s_cpu_quantity_to_cores("500m") - 0.5).abs() < 1e-9);
        assert!((parse_k8s_cpu_quantity_to_cores("1500m") - 1.5).abs() < 1e-9);
        assert!((parse_k8s_cpu_quantity_to_cores("1000000000n") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn pod_allocated_sums_limits_per_container() {
        use k8s_openapi::api::core::v1::{Container, Pod, PodSpec, ResourceRequirements};
        use std::collections::BTreeMap;

        let mut limits = BTreeMap::new();
        limits.insert(
            "cpu".to_string(),
            k8s_openapi::apimachinery::pkg::api::resource::Quantity("500m".to_string()),
        );
        let c0 = Container {
            name: "compute".to_string(),
            resources: Some(ResourceRequirements {
                limits: Some(limits),
                ..Default::default()
            }),
            ..Default::default()
        };
        let pod = Pod {
            spec: Some(PodSpec {
                containers: vec![c0],
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!((pod_allocated_cpu_cores(&pod) - 0.5).abs() < 1e-9);
    }
}
