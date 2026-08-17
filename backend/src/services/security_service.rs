// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::Result;
use crate::kube::virt;
use crate::namespace_scope::NamespaceScope;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityReport {
    pub vm_name: String,
    pub namespace: String,
    pub overall_score: f64,
    pub findings: Vec<SecurityFinding>,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityFinding {
    pub category: String,
    pub severity: String,
    pub title: String,
    pub description: String,
    pub remediation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterSecurityReport {
    pub total_vms: usize,
    pub average_score: f64,
    pub critical_count: usize,
    pub warning_count: usize,
    pub vm_reports: Vec<SecurityReport>,
}

pub struct SecurityService {
    kube: ClusterKube,
}

impl SecurityService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Scan a single VM for security issues
    pub async fn scan_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<SecurityReport> {
        let client = self.kube.client(cluster_id).await?;
        let vm = virt::get_vm(client, namespace, name).await?;
        let findings = self.check_vm(&vm);
        let overall_score = Self::calculate_score(&findings);

        Ok(SecurityReport {
            vm_name: name.to_string(),
            namespace: namespace.to_string(),
            overall_score,
            findings,
            checked_at: Utc::now().to_rfc3339(),
        })
    }

    /// Scan all VMs in the given scope and aggregate results.
    pub async fn scan_cluster(
        &self,
        cluster_id: Option<&str>,
        scope: NamespaceScope,
    ) -> Result<ClusterSecurityReport> {
        let client = self.kube.client(cluster_id).await?;
        let vms = crate::kube::scoped_list::list_vms(client, &scope).await?;
        let total_vms = vms.len();

        let mut vm_reports = Vec::with_capacity(total_vms);
        let mut critical_count: usize = 0;
        let mut warning_count: usize = 0;
        let mut score_sum: f64 = 0.0;

        for vm in &vms {
            let vm_name = vm.metadata.name.clone().unwrap_or_default();
            let namespace = vm
                .metadata
                .namespace
                .clone()
                .unwrap_or_else(|| "default".to_string());
            let findings = self.check_vm(vm);

            critical_count += findings.iter().filter(|f| f.severity == "critical").count();
            warning_count += findings.iter().filter(|f| f.severity == "warning").count();

            let overall_score = Self::calculate_score(&findings);
            score_sum += overall_score;

            vm_reports.push(SecurityReport {
                vm_name,
                namespace,
                overall_score,
                findings,
                checked_at: Utc::now().to_rfc3339(),
            });
        }

        let average_score = if total_vms > 0 {
            score_sum / total_vms as f64
        } else {
            100.0
        };

        Ok(ClusterSecurityReport {
            total_vms,
            average_score,
            critical_count,
            warning_count,
            vm_reports,
        })
    }

    /// Run all heuristic checks against a single VM and collect findings
    fn check_vm(&self, vm: &virt::VirtualMachine) -> Vec<SecurityFinding> {
        let mut findings = Vec::new();

        self.check_resource_limits(vm, &mut findings);
        self.check_image_policy(vm, &mut findings);
        self.check_network_exposure(vm, &mut findings);
        self.check_cloud_init_credentials(vm, &mut findings);
        self.check_running_state(vm, &mut findings);
        self.check_label_hygiene(vm, &mut findings);

        findings
    }

    /// Check 1: Does the VM have CPU/memory limits set?
    fn check_resource_limits(
        &self,
        vm: &virt::VirtualMachine,
        findings: &mut Vec<SecurityFinding>,
    ) {
        let resources = &vm.spec.template.spec.domain.resources;

        if resources.limits.is_none() {
            findings.push(SecurityFinding {
                category: "resource_limits".to_string(),
                severity: "warning".to_string(),
                title: "No resource limits configured".to_string(),
                description: "The VM does not have CPU/memory limits set. Without limits, the VM could consume excessive cluster resources.".to_string(),
                remediation: "Add resource limits in the VM spec under domain.resources.limits with appropriate cpu and memory values.".to_string(),
            });
        } else if let Some(limits) = &resources.limits {
            if limits.cpu.is_empty() && limits.memory.is_empty() {
                findings.push(SecurityFinding {
                    category: "resource_limits".to_string(),
                    severity: "warning".to_string(),
                    title: "No resource limits configured".to_string(),
                    description:
                        "The VM has an empty limits block with no CPU or memory limits set."
                            .to_string(),
                    remediation: "Set cpu and memory values in domain.resources.limits."
                        .to_string(),
                });
            } else {
                findings.push(SecurityFinding {
                    category: "resource_limits".to_string(),
                    severity: "pass".to_string(),
                    title: "Resource limits configured".to_string(),
                    description: format!(
                        "CPU limit: {}, Memory limit: {}",
                        if limits.cpu.is_empty() {
                            "not set"
                        } else {
                            &limits.cpu
                        },
                        if limits.memory.is_empty() {
                            "not set"
                        } else {
                            &limits.memory
                        }
                    ),
                    remediation: String::new(),
                });
            }
        }
    }

    /// Check 2: Does the container disk image use :latest tag or no tag?
    fn check_image_policy(&self, vm: &virt::VirtualMachine, findings: &mut Vec<SecurityFinding>) {
        if let Some(volumes) = &vm.spec.template.spec.volumes {
            for vol in volumes {
                if let Some(cd) = &vol.container_disk {
                    let image = &cd.image;
                    if image.ends_with(":latest") || !image.contains(':') {
                        findings.push(SecurityFinding {
                            category: "image_policy".to_string(),
                            severity: "warning".to_string(),
                            title: "Mutable image tag (:latest)".to_string(),
                            description: format!(
                                "Container disk '{}' uses a mutable image tag. This makes deployments non-reproducible and may pull unexpected versions.",
                                image
                            ),
                            remediation: "Pin the image to a specific version tag or digest (e.g., myimage:v1.2.3 or myimage@sha256:...).".to_string(),
                        });
                    } else {
                        findings.push(SecurityFinding {
                            category: "image_policy".to_string(),
                            severity: "pass".to_string(),
                            title: "Image tag is pinned".to_string(),
                            description: format!(
                                "Container disk '{}' uses a specific version tag.",
                                image
                            ),
                            remediation: String::new(),
                        });
                    }
                }
            }
        }
    }

    /// Check 3: Does the VM use masquerade networking?
    fn check_network_exposure(
        &self,
        vm: &virt::VirtualMachine,
        findings: &mut Vec<SecurityFinding>,
    ) {
        let interfaces = &vm.spec.template.spec.domain.devices.interfaces;
        if let Some(ifaces) = interfaces {
            for iface in ifaces {
                if iface.masquerade.is_some() {
                    findings.push(SecurityFinding {
                        category: "network_exposure".to_string(),
                        severity: "info".to_string(),
                        title: "VM uses masquerade networking (NAT'd)".to_string(),
                        description: format!(
                            "Interface '{}' uses masquerade mode. The VM is behind NAT and not directly accessible from the cluster network.",
                            iface.name
                        ),
                        remediation: "If direct network access is needed, consider using bridge or SR-IOV networking instead.".to_string(),
                    });
                }
            }
        }
    }

    /// Check 4: Does any volume have cloud-init with plain text password?
    fn check_cloud_init_credentials(
        &self,
        vm: &virt::VirtualMachine,
        findings: &mut Vec<SecurityFinding>,
    ) {
        if let Some(volumes) = &vm.spec.template.spec.volumes {
            for vol in volumes {
                let cloud_init_data = vol
                    .cloud_init_no_cloud
                    .as_ref()
                    .or(vol.cloud_init_config_drive.as_ref());

                if let Some(ci) = cloud_init_data {
                    if ci.get("userDataSecretRef").is_some() {
                        findings.push(SecurityFinding {
                            category: "credentials".to_string(),
                            severity: "pass".to_string(),
                            title: "Cloud-init userdata references a Secret".to_string(),
                            description: format!(
                                "Volume '{}' uses userDataSecretRef; userdata is not inlined on the VM object.",
                                vol.name
                            ),
                            remediation: String::new(),
                        });
                        continue;
                    }
                    // Check if the JSON value contains a "password" key
                    let has_password = Self::json_contains_key(ci, "password");

                    if has_password {
                        findings.push(SecurityFinding {
                            category: "credentials".to_string(),
                            severity: "critical".to_string(),
                            title: "Plain text credentials in cloud-init".to_string(),
                            description: format!(
                                "Volume '{}' contains cloud-init data with a plain text password. This is a security risk as it may be visible in the API.",
                                vol.name
                            ),
                            remediation: "Use SSH keys instead of passwords, or store credentials in a Kubernetes Secret and reference it.".to_string(),
                        });
                    } else {
                        findings.push(SecurityFinding {
                            category: "credentials".to_string(),
                            severity: "pass".to_string(),
                            title: "No plain text credentials in cloud-init".to_string(),
                            description: format!(
                                "Volume '{}' has cloud-init data without exposed passwords.",
                                vol.name
                            ),
                            remediation: String::new(),
                        });
                    }
                }
            }
        }
    }

    /// Check 5: Is the VM set to running=true but has no auto-restart policy?
    fn check_running_state(&self, vm: &virt::VirtualMachine, findings: &mut Vec<SecurityFinding>) {
        let is_running = vm.spec.running.unwrap_or(false);
        if is_running {
            // KubeVirt VMs don't have a separate restart policy field in this CRD layout;
            // the running field itself governs reconciliation. Flag as info if no
            // explicit run strategy is configured (basic heuristic).
            findings.push(SecurityFinding {
                category: "security_context".to_string(),
                severity: "info".to_string(),
                title: "No restart policy configured".to_string(),
                description: "The VM is set to running=true but relies on the default reconciliation behavior. Consider setting an explicit run strategy.".to_string(),
                remediation: "Set spec.runStrategy (e.g., 'Always', 'RerunOnFailure') for explicit restart behavior.".to_string(),
            });
        }
    }

    /// Check 6: Does the VM have the managed-by label?
    fn check_label_hygiene(&self, vm: &virt::VirtualMachine, findings: &mut Vec<SecurityFinding>) {
        let has_managed_by = vm
            .metadata
            .labels
            .as_ref()
            .map(|labels| labels.contains_key("managed-by"))
            .unwrap_or(false);

        if has_managed_by {
            findings.push(SecurityFinding {
                category: "security_context".to_string(),
                severity: "pass".to_string(),
                title: "VM has managed-by label".to_string(),
                description:
                    "The VM is properly labeled with a 'managed-by' label for tracking ownership."
                        .to_string(),
                remediation: String::new(),
            });
        } else {
            findings.push(SecurityFinding {
                category: "security_context".to_string(),
                severity: "info".to_string(),
                title: "Missing managed-by label".to_string(),
                description: "The VM does not have a 'managed-by' label. This makes it harder to track ownership and management tooling.".to_string(),
                remediation: "Add a 'managed-by' label to the VM metadata (e.g., managed-by: ragnarok).".to_string(),
            });
        }
    }

    /// Calculate the overall security score from findings
    fn calculate_score(findings: &[SecurityFinding]) -> f64 {
        let critical = findings.iter().filter(|f| f.severity == "critical").count() as f64;
        let warning = findings.iter().filter(|f| f.severity == "warning").count() as f64;
        let info = findings.iter().filter(|f| f.severity == "info").count() as f64;

        let score = 100.0 - (critical * 25.0) - (warning * 10.0) - (info * 3.0);
        score.clamp(0.0, 100.0)
    }

    /// Recursively check if a JSON value contains a specific key
    fn json_contains_key(value: &serde_json::Value, key: &str) -> bool {
        match value {
            serde_json::Value::Object(map) => {
                map.keys().any(|k| k.to_lowercase().contains(key))
                    || map.values().any(|v| Self::json_contains_key(v, key))
            }
            serde_json::Value::Array(arr) => arr.iter().any(|v| Self::json_contains_key(v, key)),
            serde_json::Value::String(s) => {
                // Check for YAML-style keys (e.g., "password:" or "password =")
                let lower = s.to_lowercase();
                lower.contains(&format!("{}:", key)) || lower.contains(&format!("{} :", key))
            }
            _ => false,
        }
    }
}
