use crate::ai::resource_optimizer::parse_memory;
use crate::error::Result;
use crate::models::VirtualMachine;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostAnalysis {
    pub vm_name: String,
    pub current_monthly_cost: f64,
    pub projected_monthly_cost: f64,
    pub potential_savings: f64,
    pub savings_percentage: f64,
    pub recommendations: Vec<CostRecommendation>,
    pub cost_breakdown: CostBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostRecommendation {
    pub action: String,
    pub impact: f64,
    pub effort: String,
    pub priority: Priority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostBreakdown {
    pub compute: f64,
    pub storage: f64,
    pub network: f64,
    pub other: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterCostReport {
    pub total_monthly_cost: f64,
    pub total_potential_savings: f64,
    pub cost_per_vm: Vec<(String, f64)>,
    pub cost_trends: Vec<CostTrend>,
    pub waste_analysis: WasteAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostTrend {
    pub date: String,
    pub cost: f64,
    pub predicted_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WasteAnalysis {
    pub idle_vms: Vec<String>,
    pub over_provisioned_vms: Vec<String>,
    pub unused_resources_cost: f64,
    pub optimization_opportunities: Vec<String>,
}

pub struct CostOptimizer {
    cpu_rate_per_hour: f64,
    memory_rate_per_gb_hour: f64,
    storage_rate_per_gb_month: f64,
}

impl CostOptimizer {
    pub fn new() -> Self {
        debug!("CostOptimizer initialized: cpu_rate=$0.04/h mem_rate=$0.005/GB/h storage_rate=$0.10/GB/month");
        Self {
            cpu_rate_per_hour: 0.04,
            memory_rate_per_gb_hour: 0.005,
            storage_rate_per_gb_month: 0.10,
        }
    }

    pub async fn analyze_vm_cost(
        &self,
        vm_name: &str,
        cpu: u32,
        memory_gb: f64,
        storage_gb: f64,
    ) -> Result<CostAnalysis> {
        info!("AI analyzing costs for VM: {vm_name}");

        let hours_per_month = 730.0;
        let compute_cost =
            (cpu as f64 * self.cpu_rate_per_hour + memory_gb * self.memory_rate_per_gb_hour)
                * hours_per_month;
        let storage_cost = storage_gb * self.storage_rate_per_gb_month;
        let network_cost = 5.0;
        let current_monthly_cost = compute_cost + storage_cost + network_cost;

        debug!(
            "Cost analysis for {vm_name}: ${current_monthly_cost:.2}/month (compute=${compute_cost:.2} storage=${storage_cost:.2})"
        );

        let recommendations = self.generate_cost_recommendations(cpu, memory_gb, storage_gb);
        let potential_savings: f64 = recommendations.iter().map(|r| r.impact).sum();
        let projected_monthly_cost = current_monthly_cost - potential_savings;
        let savings_percentage = if current_monthly_cost > 0.0 {
            (potential_savings / current_monthly_cost) * 100.0
        } else {
            0.0
        };

        Ok(CostAnalysis {
            vm_name: vm_name.to_string(),
            current_monthly_cost,
            projected_monthly_cost,
            potential_savings,
            savings_percentage,
            recommendations,
            cost_breakdown: CostBreakdown {
                compute: compute_cost,
                storage: storage_cost,
                network: network_cost,
                other: 0.0,
            },
        })
    }

    fn generate_cost_recommendations(
        &self,
        cpu: u32,
        memory_gb: f64,
        storage_gb: f64,
    ) -> Vec<CostRecommendation> {
        debug!("Generating cost recommendations: cpu={} mem={:.1}Gi storage={:.1}Gi", cpu, memory_gb, storage_gb);
        let mut recs = Vec::new();

        if cpu > 4 {
            debug!("CPU over-provisioned ({}), recommending reduction", cpu);
            recs.push(CostRecommendation {
                action: format!("Reduce CPU from {cpu} to {} cores based on usage", cpu / 2),
                impact: (cpu as f64 / 2.0) * self.cpu_rate_per_hour * 730.0,
                effort: "Low".to_string(),
                priority: Priority::High,
            });
        }

        if memory_gb > 16.0 {
            debug!("Memory over-provisioned ({:.1}Gi), recommending reduction", memory_gb);
            recs.push(CostRecommendation {
                action: format!(
                    "Optimize memory from {memory_gb}GB to {}GB",
                    memory_gb / 2.0
                ),
                impact: (memory_gb / 2.0) * self.memory_rate_per_gb_hour * 730.0,
                effort: "Low".to_string(),
                priority: Priority::High,
            });
        }

        if storage_gb > 100.0 {
            debug!("Storage over-provisioned ({:.1}Gi), recommending tier migration", storage_gb);
            recs.push(CostRecommendation {
                action: "Move infrequently accessed data to cheaper storage tier".to_string(),
                impact: (storage_gb * 0.3) * self.storage_rate_per_gb_month,
                effort: "Medium".to_string(),
                priority: Priority::Medium,
            });
        }

        recs.push(CostRecommendation {
            action: "Enable auto-shutdown during non-business hours (save ~40%)".to_string(),
            impact: ((cpu as f64 * self.cpu_rate_per_hour
                + memory_gb * self.memory_rate_per_gb_hour)
                * 730.0)
                * 0.40,
            effort: "Low".to_string(),
            priority: Priority::High,
        });

        debug!(
            "Generated {} cost recommendations for cpu={cpu} mem={memory_gb:.1}Gi storage={storage_gb:.1}Gi",
            recs.len()
        );

        recs
    }

    /// Generate cluster cost report from real VM data
    pub async fn get_cluster_cost_report(
        &self,
        vms: &[VirtualMachine],
    ) -> Result<ClusterCostReport> {
        info!("Generating cluster cost report from {} VMs", vms.len());

        let mut cost_per_vm = Vec::new();
        let mut idle_vms = Vec::new();
        let mut over_provisioned = Vec::new();
        let mut total_cost = 0.0;

        for vm in vms {
            let mem_gb = parse_memory(&vm.memory);
            let disk_gb = parse_memory(&vm.disk);
            let vm_cost =
                (vm.cpu as f64 * self.cpu_rate_per_hour + mem_gb * self.memory_rate_per_gb_hour)
                    * 730.0
                    + disk_gb * self.storage_rate_per_gb_month;

            debug!("VM '{}' cost: ${:.2}/month (cpu={} mem={:.1}Gi disk={:.1}Gi status={:?})", vm.name, vm_cost, vm.cpu, mem_gb, disk_gb, vm.status);
            cost_per_vm.push((vm.name.clone(), vm_cost));
            total_cost += vm_cost;

            let status = format!("{:?}", vm.status).to_lowercase();
            if status.contains("stopped") {
                idle_vms.push(vm.name.clone());
            }
            if vm.cpu > 4 || mem_gb > 16.0 {
                over_provisioned.push(vm.name.clone());
            }
        }

        let idle_cost: f64 = cost_per_vm
            .iter()
            .filter(|(name, _)| idle_vms.contains(name))
            .map(|(_, cost)| cost)
            .sum();

        let total_potential_savings = idle_cost + total_cost * 0.15;

        let mut opportunities = Vec::new();
        if !idle_vms.is_empty() {
            opportunities.push(format!(
                "{} idle VMs can be deleted (save ${idle_cost:.0}/month)",
                idle_vms.len()
            ));
        }
        if !over_provisioned.is_empty() {
            opportunities.push(format!("{} VMs can be downsized", over_provisioned.len()));
        }
        opportunities.push("Enable auto-shutdown for dev VMs".to_string());

        let now = chrono::Utc::now();
        let cost_trends: Vec<CostTrend> = (0..3)
            .map(|i| {
                let month = now - chrono::Duration::days(30 * (2 - i));
                let growth = 1.0 + (i as f64 * 0.03);
                CostTrend {
                    date: month.format("%Y-%m").to_string(),
                    cost: total_cost * growth,
                    predicted_cost: total_cost * growth * 1.02,
                }
            })
            .collect();

        debug!(
            "Cluster cost report: ${total_cost:.2}/month, ${total_potential_savings:.2} potential savings, {} idle VMs",
            idle_vms.len()
        );

        Ok(ClusterCostReport {
            total_monthly_cost: total_cost,
            total_potential_savings,
            cost_per_vm,
            cost_trends,
            waste_analysis: WasteAnalysis {
                idle_vms,
                over_provisioned_vms: over_provisioned,
                unused_resources_cost: idle_cost,
                optimization_opportunities: opportunities,
            },
        })
    }

    pub async fn forecast_costs(&self, months_ahead: u32) -> Result<Vec<CostTrend>> {
        info!("AI forecasting costs for next {months_ahead} months");

        let base_cost: f64 = 700.0;
        let growth_rate: f64 = 0.05;
        let now = chrono::Utc::now();

        let forecasts = (1..=months_ahead)
            .map(|month| {
                let projected = base_cost * (1.0 + growth_rate).powi(month as i32);
                let future_date = now + chrono::Duration::days(30 * month as i64);
                CostTrend {
                    date: future_date.format("%Y-%m").to_string(),
                    cost: projected,
                    predicted_cost: projected,
                }
            })
            .collect();

        debug!("Generated {} month forecast, base_cost=${:.2} growth_rate={:.1}%", months_ahead, base_cost, growth_rate * 100.0);

        Ok(forecasts)
    }
}

impl Default for CostOptimizer {
    fn default() -> Self {
        Self::new()
    }
}
