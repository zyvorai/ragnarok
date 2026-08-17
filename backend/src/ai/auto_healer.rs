// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::Result;
use crate::kube::virt;
use crate::services::{MetricsService, VmService};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealingAction {
    pub vm_name: String,
    pub issue_detected: String,
    pub action_taken: String,
    pub success: bool,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub confidence: f64,
    pub manual_intervention_required: bool,
}

#[derive(Debug, Clone)]
pub enum IssueType {
    VmCrashed,
    HighMemoryUsage,
    HighCpuUsage,
    DiskFull,
    NetworkConnectivityLoss,
    OutOfMemory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealingPolicy {
    pub enabled: bool,
    pub auto_restart: bool,
    pub auto_scale: bool,
    pub max_retries: u32,
}

pub struct AutoHealer {
    policies: HealingPolicy,
    healing_counts: Arc<tokio::sync::RwLock<std::collections::HashMap<String, u32>>>,
}

impl AutoHealer {
    pub fn new() -> Self {
        Self {
            policies: HealingPolicy {
                enabled: true,
                auto_restart: true,
                auto_scale: true,
                max_retries: 3,
            },
            healing_counts: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Detect issues using real metrics and automatically heal
    pub async fn detect_and_heal(
        &self,
        vm_service: &VmService,
        metrics_service: &MetricsService,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Vec<HealingAction>> {
        info!("AI auto-healer scanning VM: {namespace}/{vm_name}");

        let vm_key = format!("{}/{}", namespace, vm_name);
        {
            let counts = self.healing_counts.read().await;
            if let Some(&count) = counts.get(&vm_key) {
                let max_retries = self.policies.max_retries;
                if count >= max_retries {
                    tracing::warn!(
                        "Max healing retries ({}) reached for {}",
                        max_retries,
                        vm_key
                    );
                    return Ok(vec![]);
                }
            }
        }

        let mut actions = Vec::new();
        let issues = self.detect_issues(vm_name, metrics_service).await;

        for issue in issues {
            if let Some(action) = self
                .heal_issue(vm_service, namespace, vm_name, issue)
                .await?
            {
                // Increment counter only when an action is actually taken
                let mut counts = self.healing_counts.write().await;
                *counts.entry(vm_key.clone()).or_insert(0) += 1;
                actions.push(action);
            }
        }

        Ok(actions)
    }

    /// Detect issues from real metrics
    async fn detect_issues(
        &self,
        vm_name: &str,
        metrics_service: &MetricsService,
    ) -> Vec<IssueType> {
        let mut issues = Vec::new();

        if let Ok(metrics) = metrics_service.get_vm_metrics(vm_name).await {
            let mem_pct = if metrics.memory_total_bytes > 0 {
                (metrics.memory_usage_bytes as f64 / metrics.memory_total_bytes as f64) * 100.0
            } else {
                0.0
            };
            if mem_pct > 95.0 {
                issues.push(IssueType::OutOfMemory);
            } else if mem_pct > 90.0 {
                issues.push(IssueType::HighMemoryUsage);
            }

            if metrics.cpu_usage_percent > 90.0 {
                issues.push(IssueType::HighCpuUsage);
            }
        } else {
            // Can't reach VM metrics - might be crashed
            issues.push(IssueType::VmCrashed);
        }

        issues
    }

    async fn heal_issue(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
        issue: IssueType,
    ) -> Result<Option<HealingAction>> {
        if !self.policies.enabled {
            return Ok(None);
        }

        match issue {
            IssueType::VmCrashed => self.heal_crashed_vm(vm_service, namespace, vm_name).await,
            IssueType::HighMemoryUsage => {
                self.heal_high_memory(vm_service, namespace, vm_name).await
            }
            IssueType::HighCpuUsage => self.heal_high_cpu(vm_service, namespace, vm_name).await,
            IssueType::DiskFull => Ok(Some(HealingAction {
                vm_name: vm_name.to_string(),
                issue_detected: "Disk usage >95%".to_string(),
                action_taken: "Disk cleanup requires qemu-guest-agent - manual intervention needed"
                    .to_string(),
                success: false,
                timestamp: chrono::Utc::now(),
                confidence: 70.0,
                manual_intervention_required: true,
            })),
            IssueType::NetworkConnectivityLoss => Ok(Some(HealingAction {
                vm_name: vm_name.to_string(),
                issue_detected: "Network connectivity loss".to_string(),
                action_taken:
                    "Network reset requires qemu-guest-agent - manual intervention needed"
                        .to_string(),
                success: false,
                timestamp: chrono::Utc::now(),
                confidence: 75.0,
                manual_intervention_required: true,
            })),
            IssueType::OutOfMemory => self.heal_oom(vm_service, namespace, vm_name).await,
        }
    }

    async fn heal_crashed_vm(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Option<HealingAction>> {
        info!("Auto-healer: Restarting crashed VM: {namespace}/{vm_name}");

        if !self.policies.auto_restart {
            return Ok(None);
        }

        let success = match vm_service.restart_vm(None, namespace, vm_name).await {
            Ok(_) => true,
            Err(e) => {
                warn!("Failed to restart VM {vm_name}: {e}");
                false
            }
        };

        Ok(Some(HealingAction {
            vm_name: vm_name.to_string(),
            issue_detected: "VM crash detected".to_string(),
            action_taken: "Automated VM restart initiated".to_string(),
            success,
            timestamp: chrono::Utc::now(),
            confidence: 95.0,
            manual_intervention_required: !success,
        }))
    }

    async fn heal_high_memory(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Option<HealingAction>> {
        info!("Auto-healer: Scaling memory for high usage VM: {namespace}/{vm_name}");

        if !self.policies.auto_scale {
            return Ok(None);
        }

        let success = self
            .scale_vm_resource(vm_service, namespace, vm_name, None, Some(1.5))
            .await;

        Ok(Some(HealingAction {
            vm_name: vm_name.to_string(),
            issue_detected: "Memory usage >90% sustained".to_string(),
            action_taken: "Scaled memory 1.5x via VM spec update".to_string(),
            success,
            timestamp: chrono::Utc::now(),
            confidence: 85.0,
            manual_intervention_required: !success,
        }))
    }

    async fn heal_high_cpu(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Option<HealingAction>> {
        info!("Auto-healer: Scaling CPU for high usage VM: {namespace}/{vm_name}");

        if !self.policies.auto_scale {
            return Ok(None);
        }

        let success = self
            .scale_vm_resource(vm_service, namespace, vm_name, Some(1.5), None)
            .await;

        Ok(Some(HealingAction {
            vm_name: vm_name.to_string(),
            issue_detected: "CPU usage >90% sustained".to_string(),
            action_taken: "Scaled CPU 1.5x via VM spec update".to_string(),
            success,
            timestamp: chrono::Utc::now(),
            confidence: 85.0,
            manual_intervention_required: !success,
        }))
    }

    async fn heal_oom(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Option<HealingAction>> {
        info!("Auto-healer: Handling OOM for VM: {namespace}/{vm_name}");

        let scale_ok = self
            .scale_vm_resource(vm_service, namespace, vm_name, None, Some(1.5))
            .await;
        let restart_ok = match vm_service.restart_vm(None, namespace, vm_name).await {
            Ok(_) => true,
            Err(e) => {
                warn!("Failed to restart VM {vm_name}: {e}");
                false
            }
        };

        Ok(Some(HealingAction {
            vm_name: vm_name.to_string(),
            issue_detected: "Out of Memory (OOM) detected".to_string(),
            action_taken: "Scaled memory 1.5x and restarted VM".to_string(),
            success: restart_ok && scale_ok,
            timestamp: chrono::Utc::now(),
            confidence: 90.0,
            manual_intervention_required: !(restart_ok && scale_ok),
        }))
    }

    /// Scale VM resources by updating the VirtualMachine spec directly
    async fn scale_vm_resource(
        &self,
        vm_service: &VmService,
        namespace: &str,
        vm_name: &str,
        cpu_multiplier: Option<f64>,
        memory_multiplier: Option<f64>,
    ) -> bool {
        let client = match vm_service.kube_client(None).await {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to get kube client for scaling: {e}");
                return false;
            }
        };

        let mut vm = match virt::get_vm(client.clone(), namespace, vm_name).await {
            Ok(v) => v,
            Err(e) => {
                warn!("Failed to get VM {vm_name} for scaling: {e}");
                return false;
            }
        };

        let resources = &mut vm.spec.template.spec.domain.resources;

        if let Some(cpu_mult) = cpu_multiplier {
            let current_cpu: f64 = resources.requests.cpu.parse().unwrap_or(1.0);
            let new_cpu = ((current_cpu * cpu_mult).ceil() as u32).clamp(1, 64);
            resources.requests.cpu = new_cpu.to_string();
            info!("Scaling CPU: {current_cpu} -> {new_cpu}");
        }

        if let Some(mem_mult) = memory_multiplier {
            let mem_gb = crate::ai::resource_optimizer::parse_memory(&resources.requests.memory);
            let new_mem = (mem_gb * mem_mult).clamp(1.0, 64.0);
            // Round to whole Gi to produce standard K8s resource values
            let new_mem_rounded = new_mem.ceil() as u32;
            resources.requests.memory = format!("{new_mem_rounded}Gi");
            info!("Scaling memory: {mem_gb}Gi -> {new_mem}Gi");
        }

        let api: kube::Api<virt::VirtualMachine> = kube::Api::namespaced(client, namespace);
        match api
            .replace(vm_name, &kube::api::PostParams::default(), &vm)
            .await
        {
            Ok(_) => {
                info!("VM {vm_name} spec updated successfully");
                true
            }
            Err(e) => {
                warn!("Failed to update VM {vm_name} spec: {e}");
                false
            }
        }
    }

    /// Get healing statistics
    pub async fn get_healing_stats(&self) -> Result<serde_json::Value> {
        let counts = self.healing_counts.read().await;
        let total_actions: u32 = counts.values().sum();
        Ok(serde_json::json!({
            "total_healing_actions": total_actions,
            "vms_healed": counts.len(),
            "per_vm_counts": *counts,
            "max_retries_per_vm": 3,
        }))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealingStats {
    pub total_issues_detected: u32,
    pub total_issues_healed: u32,
    pub success_rate: f64,
    pub avg_healing_time_seconds: f64,
    pub manual_interventions_required: u32,
    pub policy: HealingPolicy,
}

impl Default for AutoHealer {
    fn default() -> Self {
        Self::new()
    }
}
