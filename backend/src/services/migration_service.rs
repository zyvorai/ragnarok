// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use crate::error::{AppError, Result};
use crate::kube::virt;
use crate::services::cluster_manager::ClusterManager;
use chrono::{DateTime, Utc};
use kube::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationDetail {
    pub name: String,
    pub vmi_name: String,
    pub namespace: String,
    pub phase: String,
    pub source_node: Option<String>,
    pub target_node: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub completed: bool,
    pub failed: bool,
    pub progress_percent: Option<f64>,
    pub estimated_eta_seconds: Option<u64>,
    pub data_transferred_bytes: Option<u64>,
    pub bandwidth_bytes_per_sec: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationSummary {
    pub name: String,
    pub namespace: String,
    pub vmi_name: String,
    pub phase: String,
    pub source_node: Option<String>,
    pub target_node: Option<String>,
    pub completed: bool,
    pub failed: bool,
}

pub struct MigrationService {
    clusters: Arc<ClusterManager>,
}

impl MigrationService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self { clusters }
    }

    async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }

    /// Trigger a live migration for a VMI, optionally targeting a specific node.
    pub async fn migrate_vm(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vmi_name: &str,
    ) -> Result<MigrationDetail> {
        self.migrate_vm_to(cluster_id, namespace, vmi_name, None)
            .await
    }

    /// Trigger a live migration with optional target node.
    pub async fn migrate_vm_to(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        vmi_name: &str,
        target_node: Option<&str>,
    ) -> Result<MigrationDetail> {
        let client = self.client(cluster_id).await?;

        crate::confidential::migration_gate::enforce_attested_migration(
            &client,
            namespace,
            vmi_name,
            target_node,
        )
        .await?;

        if let Some(node) = target_node {
            let api: kube::Api<virt::VirtualMachineInstance> =
                kube::Api::namespaced(client.clone(), namespace);
            let patch = serde_json::json!({
                "metadata": {
                    "annotations": {
                        "kubevirt.io/migrationTargetNode": node
                    }
                }
            });
            api.patch(
                vmi_name,
                &kube::api::PatchParams::apply("ragnarok"),
                &kube::api::Patch::Merge(patch),
            )
            .await
            .map_err(|e| {
                AppError::Internal(format!(
                    "Failed to set migration target node for VMI {}: {}",
                    vmi_name, e
                ))
            })?;
            tracing::info!("Set migration target node to '{}' for VMI {}", node, vmi_name);
        }

        let migration = virt::create_migration(client, namespace, vmi_name)
            .await
            .map_err(|e| {
                AppError::Internal(format!(
                    "Failed to create migration for VMI {}: {}",
                    vmi_name, e
                ))
            })?;

        Ok(migration_to_detail(&migration, namespace))
    }

    /// Get migration status, enriched with metrics when available.
    pub async fn get_migration_status(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<MigrationDetail> {
        let client = self.client(cluster_id).await?;
        let migration = virt::get_migration(client, namespace, name).await.map_err(|e| {
            AppError::Internal(format!("Failed to get migration {}: {}", name, e))
        })?;

        let mut detail = migration_to_detail(&migration, namespace);

        if !detail.completed && !detail.failed {
            self.enrich_with_metrics(&mut detail).await;
        }

        Ok(detail)
    }

    /// List migrations in the given namespace scope.
    pub async fn list_migrations(
        &self,
        cluster_id: Option<&str>,
        scope: crate::namespace_scope::NamespaceScope,
    ) -> Result<Vec<MigrationSummary>> {
        let client = self.client(cluster_id).await?;
        let migrations = crate::kube::scoped_list::list_migrations(client, &scope)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list migrations: {}", e)))?;

        Ok(migrations.iter().map(migration_to_summary).collect())
    }

    /// Cancel (delete) a migration.
    pub async fn cancel_migration(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<()> {
        let client = self.client(cluster_id).await?;
        virt::cancel_migration(client, namespace, name)
            .await
            .map_err(|e| {
                AppError::Internal(format!("Failed to cancel migration {}: {}", name, e))
            })?;
        Ok(())
    }

    /// Try to enrich migration detail with Prometheus metrics.
    async fn enrich_with_metrics(&self, detail: &mut MigrationDetail) {
        if crate::services::metrics_service::MetricsService::validate_promql_label(&detail.vmi_name)
            .is_err()
        {
            tracing::warn!(
                "Skipping Prometheus enrichment: invalid VMI name '{}'",
                detail.vmi_name
            );
            return;
        }

        let prometheus_url =
            std::env::var("PROMETHEUS_URL").unwrap_or_else(|_| "http://localhost:9090".to_string());
        let http_client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(3))
            .build()
        {
            Ok(c) => c,
            Err(_) => return,
        };

        let processed = query_prometheus_value(
            &http_client,
            &prometheus_url,
            &format!(
                "kubevirt_vmi_migration_data_processed_bytes{{vmi=\"{}\"}}",
                detail.vmi_name
            ),
        )
        .await;

        let remaining = query_prometheus_value(
            &http_client,
            &prometheus_url,
            &format!(
                "kubevirt_vmi_migration_data_remaining_bytes{{vmi=\"{}\"}}",
                detail.vmi_name
            ),
        )
        .await;

        match (processed, remaining) {
            (Some(proc_bytes), Some(rem_bytes)) => {
                let total = proc_bytes + rem_bytes;
                detail.data_transferred_bytes = Some(proc_bytes as u64);
                if total > 0.0 {
                    detail.progress_percent = Some((proc_bytes / total) * 100.0);
                }

                if let Some(start) = detail.start_time {
                    let elapsed = Utc::now().signed_duration_since(start);
                    let elapsed_secs = elapsed.num_seconds().max(1) as f64;
                    let bw = proc_bytes / elapsed_secs;
                    detail.bandwidth_bytes_per_sec = Some(bw as u64);
                    if bw > 0.0 {
                        detail.estimated_eta_seconds = Some((rem_bytes / bw) as u64);
                    }
                }
            }
            _ => {
                if let Some(start) = detail.start_time {
                    let elapsed = Utc::now().signed_duration_since(start);
                    let elapsed_secs = elapsed.num_seconds().max(0) as f64;
                    let estimated_total = 60.0_f64;
                    let progress = (elapsed_secs / estimated_total * 100.0).min(95.0);
                    detail.progress_percent = Some(progress);
                    let remaining_secs = (estimated_total - elapsed_secs).max(0.0);
                    detail.estimated_eta_seconds = Some(remaining_secs as u64);
                }
            }
        }
    }
}

/// Convert a VirtualMachineInstanceMigration to MigrationDetail.
fn migration_to_detail(
    m: &virt::VirtualMachineInstanceMigration,
    namespace: &str,
) -> MigrationDetail {
    let name = m
        .metadata
        .name
        .as_deref()
        .unwrap_or("unknown")
        .to_string();
    let vmi_name = m.spec.vmi_name.clone();
    let phase = m
        .status
        .as_ref()
        .and_then(|s| s.phase.clone())
        .unwrap_or_else(|| "Pending".to_string());

    let (source_node, target_node, start_time, end_time, completed, failed) = m
        .status
        .as_ref()
        .and_then(|s| s.migration_state.as_ref())
        .map(|ms| {
            let start = ms
                .start_timestamp
                .as_deref()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let end = ms
                .end_timestamp
                .as_deref()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .map(|dt| dt.with_timezone(&Utc));
            (
                ms.source_node.clone(),
                ms.target_node.clone(),
                start,
                end,
                ms.completed.unwrap_or(false),
                ms.failed.unwrap_or(false),
            )
        })
        .unwrap_or((None, None, None, None, false, false));

    MigrationDetail {
        name,
        vmi_name,
        namespace: namespace.to_string(),
        phase,
        source_node,
        target_node,
        start_time,
        end_time,
        completed,
        failed,
        progress_percent: if completed { Some(100.0) } else { None },
        estimated_eta_seconds: None,
        data_transferred_bytes: None,
        bandwidth_bytes_per_sec: None,
    }
}

/// Convert a VirtualMachineInstanceMigration to MigrationSummary.
fn migration_to_summary(m: &virt::VirtualMachineInstanceMigration) -> MigrationSummary {
    let name = m
        .metadata
        .name
        .as_deref()
        .unwrap_or("unknown")
        .to_string();
    let vmi_name = m.spec.vmi_name.clone();
    let phase = m
        .status
        .as_ref()
        .and_then(|s| s.phase.clone())
        .unwrap_or_else(|| "Pending".to_string());
    let (source_node, target_node, completed, failed) = m
        .status
        .as_ref()
        .and_then(|s| s.migration_state.as_ref())
        .map(|ms| {
            (
                ms.source_node.clone(),
                ms.target_node.clone(),
                ms.completed.unwrap_or(false),
                ms.failed.unwrap_or(false),
            )
        })
        .unwrap_or((None, None, false, false));

    let namespace = m
        .metadata
        .namespace
        .clone()
        .unwrap_or_else(|| "default".to_string());

    MigrationSummary {
        name,
        namespace,
        vmi_name,
        phase,
        source_node,
        target_node,
        completed,
        failed,
    }
}

/// Helper: query a single Prometheus instant value.
async fn query_prometheus_value(
    client: &reqwest::Client,
    prometheus_url: &str,
    query: &str,
) -> Option<f64> {
    #[derive(Deserialize)]
    struct PromResponse {
        data: PromData,
    }
    #[derive(Deserialize)]
    struct PromData {
        result: Vec<PromResult>,
    }
    #[derive(Deserialize)]
    struct PromResult {
        value: (f64, String),
    }

    let url = format!("{}/api/v1/query", prometheus_url);
    let resp = client
        .get(&url)
        .query(&[("query", query)])
        .send()
        .await
        .ok()?;
    let prom: PromResponse = resp.json().await.ok()?;
    prom.data
        .result
        .first()
        .and_then(|r| r.value.1.parse::<f64>().ok())
}
