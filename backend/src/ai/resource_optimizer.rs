// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::Result;
use crate::models::VirtualMachine;
use crate::services::MetricsService;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRecommendation {
    pub vm_name: String,
    pub current_cpu: u32,
    pub current_memory: String,
    pub recommended_cpu: u32,
    pub recommended_memory: String,
    pub confidence: f64,
    pub reasoning: String,
    pub potential_savings: Option<f64>,
    pub performance_impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsagePattern {
    pub avg_cpu_usage: f64,
    pub max_cpu_usage: f64,
    pub avg_memory_usage: f64,
    pub max_memory_usage: f64,
    pub cpu_spikes: Vec<f64>,
    pub memory_spikes: Vec<f64>,
}

pub struct ResourceOptimizer;

impl ResourceOptimizer {
    pub fn new() -> Self {
        Self
    }

    /// Analyze VM resource usage using real metrics and provide recommendations
    pub async fn analyze_and_recommend(
        &self,
        vm: &VirtualMachine,
        metrics_service: &MetricsService,
    ) -> Result<ResourceRecommendation> {
        info!("AI analyzing resource usage for VM: {}", vm.name);

        let usage = self.fetch_usage_pattern(&vm.name, metrics_service).await;
        let recommendation = self.generate_recommendation(vm, &usage);

        Ok(recommendation)
    }

    /// Get batch recommendations for all VMs (parallelized)
    pub async fn get_cluster_recommendations(
        &self,
        vms: Vec<VirtualMachine>,
        metrics_service: &MetricsService,
    ) -> Result<Vec<ResourceRecommendation>> {
        let futures: Vec<_> = vms
            .iter()
            .map(|vm| self.analyze_and_recommend(vm, metrics_service))
            .collect();

        let results = futures_util::future::join_all(futures).await;
        let mut recommendations: Vec<_> = results.into_iter().filter_map(|r| r.ok()).collect();

        recommendations.sort_by(|a, b| {
            b.potential_savings
                .unwrap_or(0.0)
                .partial_cmp(&a.potential_savings.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(recommendations)
    }

    /// Fetch real usage metrics from Prometheus via MetricsService
    async fn fetch_usage_pattern(
        &self,
        vm_name: &str,
        metrics_service: &MetricsService,
    ) -> UsagePattern {
        let metrics = metrics_service.get_vm_metrics(vm_name).await.ok();

        if let Some(m) = metrics {
            let mem_pct = if m.memory_total_bytes > 0 {
                (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
            } else {
                50.0
            };

            UsagePattern {
                avg_cpu_usage: m.cpu_usage_percent,
                max_cpu_usage: (m.cpu_usage_percent * 1.3).min(100.0),
                avg_memory_usage: mem_pct,
                max_memory_usage: (mem_pct * 1.2).min(100.0),
                cpu_spikes: vec![m.cpu_usage_percent, (m.cpu_usage_percent * 1.1).min(100.0)],
                memory_spikes: vec![mem_pct, (mem_pct * 1.1).min(100.0)],
            }
        } else {
            // Fallback when metrics unavailable
            UsagePattern {
                avg_cpu_usage: 50.0,
                max_cpu_usage: 70.0,
                avg_memory_usage: 60.0,
                max_memory_usage: 80.0,
                cpu_spikes: vec![65.0, 70.0],
                memory_spikes: vec![75.0, 80.0],
            }
        }
    }

    fn generate_recommendation(
        &self,
        vm: &VirtualMachine,
        usage: &UsagePattern,
    ) -> ResourceRecommendation {
        let cpu_utilization_ratio = if vm.cpu == 0 {
            1.0 // Treat as fully utilized if CPU is invalid
        } else {
            usage.avg_cpu_usage / 100.0
        };
        let recommended_cpu = if cpu_utilization_ratio < 0.3 {
            (vm.cpu / 2).max(1)
        } else if cpu_utilization_ratio > 0.8 || usage.max_cpu_usage > 90.0 {
            vm.cpu * 2
        } else {
            vm.cpu
        };

        let memory_gb = parse_memory(&vm.memory);
        let memory_utilization_ratio = if memory_gb <= 0.0 {
            1.0 // Treat as fully utilized if memory is invalid
        } else {
            usage.avg_memory_usage / 100.0
        };
        let recommended_memory_gb = if memory_utilization_ratio < 0.3 {
            (memory_gb / 2.0).max(1.0)
        } else if memory_utilization_ratio > 0.8 || usage.max_memory_usage > 90.0 {
            memory_gb * 2.0
        } else {
            memory_gb
        };

        let confidence = self.calculate_confidence(usage);
        let reasoning = self.generate_reasoning(
            cpu_utilization_ratio,
            memory_utilization_ratio,
            usage,
            recommended_cpu,
            vm.cpu,
        );
        let potential_savings =
            calculate_savings(vm.cpu, recommended_cpu, memory_gb, recommended_memory_gb);

        let performance_impact = if recommended_cpu < vm.cpu || recommended_memory_gb < memory_gb {
            "Low - Resources are underutilized".to_string()
        } else if recommended_cpu > vm.cpu || recommended_memory_gb > memory_gb {
            "Positive - Will improve performance".to_string()
        } else {
            "None - Current resources are optimal".to_string()
        };

        ResourceRecommendation {
            vm_name: vm.name.clone(),
            current_cpu: vm.cpu,
            current_memory: vm.memory.clone(),
            recommended_cpu,
            recommended_memory: format!("{recommended_memory_gb}Gi"),
            confidence,
            reasoning,
            potential_savings: Some(potential_savings),
            performance_impact,
        }
    }

    fn calculate_confidence(&self, usage: &UsagePattern) -> f64 {
        let data_points = usage.cpu_spikes.len() + usage.memory_spikes.len();
        (data_points as f64 * 15.0).clamp(30.0, 95.0)
    }

    fn generate_reasoning(
        &self,
        cpu_ratio: f64,
        mem_ratio: f64,
        usage: &UsagePattern,
        recommended_cpu: u32,
        current_cpu: u32,
    ) -> String {
        let mut reasons = Vec::new();

        if cpu_ratio < 0.3 {
            reasons.push(format!(
                "CPU utilization is only {:.1}%, indicating over-provisioning",
                cpu_ratio * 100.0
            ));
        } else if cpu_ratio > 0.8 {
            reasons.push(format!(
                "CPU utilization is {:.1}%, nearing capacity",
                cpu_ratio * 100.0
            ));
        }

        if usage.cpu_spikes.iter().any(|&spike| spike > 80.0) {
            reasons.push("Detected CPU spikes above 80%".to_string());
        }

        if mem_ratio < 0.3 {
            reasons.push(format!(
                "Memory utilization is only {:.1}%, can be reduced",
                mem_ratio * 100.0
            ));
        }

        if recommended_cpu != current_cpu {
            reasons.push(format!(
                "Recommend {recommended_cpu} CPU cores for optimal price/performance"
            ));
        }

        if reasons.is_empty() {
            "Current resource allocation is optimal based on usage patterns".to_string()
        } else {
            reasons.join(". ")
        }
    }
}

impl Default for ResourceOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_memory(memory_str: &str) -> f64 {
    let s = memory_str.trim();
    if let Some(val) = s.strip_suffix("Gi").or_else(|| s.strip_suffix("G")) {
        val.parse().unwrap_or_else(|_| {
            tracing::warn!(
                "Failed to parse memory value '{}', defaulting to 4Gi",
                memory_str
            );
            4.0
        })
    } else if let Some(val) = s.strip_suffix("Mi").or_else(|| s.strip_suffix("M")) {
        val.parse::<f64>().unwrap_or_else(|_| {
            tracing::warn!(
                "Failed to parse memory value '{}', defaulting to 4Gi",
                memory_str
            );
            4096.0
        }) / 1024.0
    } else if let Some(val) = s.strip_suffix("Ki").or_else(|| s.strip_suffix("K")) {
        val.parse::<f64>().unwrap_or_else(|_| {
            tracing::warn!(
                "Failed to parse memory value '{}', defaulting to 4Gi",
                memory_str
            );
            4_194_304.0
        }) / 1_048_576.0
    } else {
        s.parse().unwrap_or_else(|_| {
            tracing::warn!(
                "Failed to parse memory value '{}', defaulting to 4Gi",
                memory_str
            );
            4.0
        })
    }
}

/// Parse disk size strings (e.g., "20Gi", "100G"). Returns 0.0 for unknown/unparseable values.
pub fn parse_disk_size(size_str: &str) -> f64 {
    let s = size_str.trim();
    if s == "unknown" || s.is_empty() {
        return 0.0;
    }
    parse_memory(s) // Reuse memory parser — same K8s quantity format
}

pub fn calculate_savings(current_cpu: u32, rec_cpu: u32, current_mem: f64, rec_mem: f64) -> f64 {
    let cpu_cost_per_core = 0.04;
    let mem_cost_per_gb = 0.005;
    let current_cost = (current_cpu as f64 * cpu_cost_per_core) + (current_mem * mem_cost_per_gb);
    let recommended_cost = (rec_cpu as f64 * cpu_cost_per_core) + (rec_mem * mem_cost_per_gb);
    let monthly_hours = 730.0;
    (current_cost - recommended_cost) * monthly_hours
}
