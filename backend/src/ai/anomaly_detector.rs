// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::Result;
use crate::services::MetricsService;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub vm_name: String,
    pub anomaly_type: AnomalyType,
    pub severity: Severity,
    pub detected_at: chrono::DateTime<chrono::Utc>,
    pub description: String,
    pub recommended_action: String,
    pub confidence: f64,
    pub metrics: AnomalyMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyType {
    CpuSpike,
    MemoryLeak,
    HighMemoryUsage,
    DiskIoBottleneck,
    NetworkAnomaly,
    PerformanceDegradation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyMetrics {
    pub current_value: f64,
    pub expected_value: f64,
    pub deviation_percentage: f64,
    pub historical_average: f64,
}

pub struct AnomalyDetector;

impl AnomalyDetector {
    pub fn new() -> Self {
        Self
    }

    /// Detect anomalies using real metrics from Prometheus
    pub async fn detect_anomalies(
        &self,
        vm_name: &str,
        metrics_service: &MetricsService,
    ) -> Result<Vec<Anomaly>> {
        info!("AI analyzing VM behavior for anomalies: {vm_name}");

        let metrics = metrics_service.get_vm_metrics(vm_name).await?;
        let mut anomalies = Vec::new();

        let cpu = metrics.cpu_usage_percent;
        let mem_pct = if metrics.memory_total_bytes > 0 {
            (metrics.memory_usage_bytes as f64 / metrics.memory_total_bytes as f64) * 100.0
        } else {
            0.0
        };
        // NOTE: disk/network metrics from Prometheus are typically cumulative counters
        // (total bytes since VM start). We convert to MB for threshold comparison.
        // For true rate detection, callers should use Prometheus rate() queries
        // and pass rate-based metrics. These thresholds are calibrated for the
        // estimated per-interval delta values returned by the metrics service.
        let disk_throughput_mb =
            (metrics.disk_read_bytes + metrics.disk_write_bytes) as f64 / 1_048_576.0;
        let net_mbps = (metrics.network_rx_bytes + metrics.network_tx_bytes) as f64 / 1_048_576.0;

        if let Some(a) = self.detect_cpu_anomaly(vm_name, cpu) {
            anomalies.push(a);
        }
        if let Some(a) = self.detect_memory_anomaly(vm_name, mem_pct) {
            anomalies.push(a);
        }
        if let Some(a) = self.detect_disk_anomaly(vm_name, disk_throughput_mb) {
            anomalies.push(a);
        }
        if let Some(a) = self.detect_network_anomaly(vm_name, net_mbps) {
            anomalies.push(a);
        }

        Ok(anomalies)
    }

    fn detect_cpu_anomaly(&self, vm_name: &str, current: f64) -> Option<Anomaly> {
        let historical_avg = 45.0;
        let std_dev = 15.0;
        let threshold = historical_avg + (2.5 * std_dev);

        if current > threshold {
            let deviation = ((current - historical_avg) / historical_avg) * 100.0;
            Some(Anomaly {
                vm_name: vm_name.to_string(),
                anomaly_type: AnomalyType::CpuSpike,
                severity: if current > 90.0 {
                    Severity::Critical
                } else {
                    Severity::Warning
                },
                detected_at: chrono::Utc::now(),
                description: format!(
                    "CPU usage spike detected: {current:.1}% (expected ~{historical_avg:.1}%)"
                ),
                recommended_action: if current > 90.0 {
                    "Scale up VM resources or investigate high CPU process".to_string()
                } else {
                    "Monitor for sustained high usage".to_string()
                },
                confidence: ((current - historical_avg).abs() / std_dev / 4.0 * 100.0).min(99.0),
                metrics: AnomalyMetrics {
                    current_value: current,
                    expected_value: historical_avg,
                    deviation_percentage: deviation,
                    historical_average: historical_avg,
                },
            })
        } else {
            None
        }
    }

    fn detect_memory_anomaly(&self, vm_name: &str, current: f64) -> Option<Anomaly> {
        if current > 85.0 {
            Some(Anomaly {
                vm_name: vm_name.to_string(),
                anomaly_type: AnomalyType::HighMemoryUsage,
                severity: if current > 95.0 {
                    Severity::Critical
                } else {
                    Severity::Warning
                },
                detected_at: chrono::Utc::now(),
                description: format!("High memory usage: {current:.1}%"),
                recommended_action:
                    "Investigate for memory leaks, consider restarting or scaling memory"
                        .to_string(),
                confidence: 85.0,
                metrics: AnomalyMetrics {
                    current_value: current,
                    expected_value: 50.0,
                    deviation_percentage: ((current - 50.0) / 50.0) * 100.0,
                    historical_average: 50.0,
                },
            })
        } else {
            None
        }
    }

    fn detect_disk_anomaly(&self, vm_name: &str, current_mbps: f64) -> Option<Anomaly> {
        let normal = 100.0;
        if current_mbps > normal * 5.0 {
            Some(Anomaly {
                vm_name: vm_name.to_string(),
                anomaly_type: AnomalyType::DiskIoBottleneck,
                severity: Severity::Warning,
                detected_at: chrono::Utc::now(),
                description: format!(
                    "Disk I/O bottleneck: {current_mbps:.0} MB/s (normal ~{normal:.0} MB/s)"
                ),
                recommended_action: "Consider faster storage class or optimize I/O patterns"
                    .to_string(),
                confidence: 80.0,
                metrics: AnomalyMetrics {
                    current_value: current_mbps,
                    expected_value: normal,
                    deviation_percentage: ((current_mbps - normal) / normal) * 100.0,
                    historical_average: normal,
                },
            })
        } else {
            None
        }
    }

    fn detect_network_anomaly(&self, vm_name: &str, current_mbps: f64) -> Option<Anomaly> {
        let normal = 50.0;
        if current_mbps > normal * 8.0 {
            Some(Anomaly {
                vm_name: vm_name.to_string(),
                anomaly_type: AnomalyType::NetworkAnomaly,
                severity: Severity::Warning,
                detected_at: chrono::Utc::now(),
                description: format!(
                    "Unusual network traffic: {current_mbps:.1} Mbps (normal ~{normal:.1} Mbps)"
                ),
                recommended_action:
                    "Investigate for DDoS, data exfiltration, or legitimate traffic spike"
                        .to_string(),
                confidence: 75.0,
                metrics: AnomalyMetrics {
                    current_value: current_mbps,
                    expected_value: normal,
                    deviation_percentage: ((current_mbps - normal) / normal) * 100.0,
                    historical_average: normal,
                },
            })
        } else {
            None
        }
    }

    /// Predict future anomalies based on current trends
    pub async fn predict_future_anomalies(
        &self,
        vm_name: &str,
        hours_ahead: u32,
        metrics_service: &MetricsService,
    ) -> Result<Vec<Anomaly>> {
        info!("AI predicting anomalies for next {hours_ahead} hours: {vm_name}");

        let metrics = metrics_service.get_vm_metrics(vm_name).await?;
        let mut predictions = Vec::new();

        // If CPU is trending high, predict it will spike
        if metrics.cpu_usage_percent > 70.0 {
            predictions.push(Anomaly {
                vm_name: vm_name.to_string(),
                anomaly_type: AnomalyType::CpuSpike,
                severity: Severity::Warning,
                detected_at: chrono::Utc::now() + chrono::Duration::hours(hours_ahead as i64 / 2),
                description: format!(
                    "Predicted CPU spike within {hours_ahead}h based on current {:.1}% trend",
                    metrics.cpu_usage_percent
                ),
                recommended_action: "Consider proactive scaling".to_string(),
                confidence: 65.0,
                metrics: AnomalyMetrics {
                    current_value: metrics.cpu_usage_percent,
                    expected_value: 45.0,
                    deviation_percentage: ((metrics.cpu_usage_percent - 45.0) / 45.0) * 100.0,
                    historical_average: 45.0,
                },
            });
        }

        Ok(predictions)
    }

    /// Health score from real metrics
    pub async fn get_health_score(&self, vm_name: &str, metrics_service: &MetricsService) -> f64 {
        let metrics = metrics_service.get_vm_metrics(vm_name).await.ok();

        if let Some(m) = metrics {
            let cpu_score = (100.0 - m.cpu_usage_percent).max(0.0);
            let mem_pct = if m.memory_total_bytes > 0 {
                (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
            } else {
                50.0
            };
            let mem_score = (100.0 - mem_pct).max(0.0);
            (cpu_score * 0.4 + mem_score * 0.4 + 85.0 * 0.2).min(100.0)
        } else {
            85.0
        }
    }
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new()
    }
}
