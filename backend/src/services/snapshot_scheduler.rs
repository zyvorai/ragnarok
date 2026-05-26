// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use chrono::Utc;
use std::sync::Arc;
use std::time::Duration;

use crate::services::leader_election::LeaderElector;
use crate::services::vm_service::VmService;
use crate::AppState;

/// Background worker: runs due snapshot schedules (cron matched against current UTC minute).
pub async fn run_snapshot_scheduler(state: AppState, leader: LeaderElector) {
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        if !leader.is_leader().await {
            continue;
        }
        if let Err(e) = tick(&state).await {
            tracing::warn!("Snapshot scheduler tick failed: {}", e);
        }
    }
}

async fn tick(state: &AppState) -> crate::error::Result<()> {
    let rows = sqlx::query_as::<_, ScheduleRow>(
        "SELECT id, vm_name, namespace, cron_expression, retention_count, last_run, cluster_id FROM snapshot_schedules WHERE enabled = 1",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

    let now = Utc::now();
    let minute = format!(
        "{} {} {} {} {}",
        now.format("%M"),
        now.format("%H"),
        now.format("%d"),
        now.format("%m"),
        now.format("%w")
    );

    for row in rows {
        if !cron_matches_minute(&row.cron_expression, &minute) {
            continue;
        }
        let last = row.last_run.as_deref().unwrap_or("");
        if last.starts_with(&now.format("%Y-%m-%d %H:%M").to_string()) {
            continue;
        }

        let snap_name = format!(
            "{}-{}",
            row.vm_name,
            now.format("%Y%m%d%H%M%S")
        );
        let cluster_id = row.cluster_id.as_deref();
        match state
            .vm_service
            .snapshot_vm(cluster_id, &row.namespace, &row.vm_name, &snap_name)
            .await
        {
            Ok(id) => {
                let ts = now.to_rfc3339();
                let _ = sqlx::query(
                    "UPDATE snapshot_schedules SET last_run = ? WHERE id = ?",
                )
                .bind(&ts)
                .bind(&row.id)
                .execute(&state.db)
                .await;
                tracing::info!(
                    "Scheduled snapshot {} for {}/{} -> {}",
                    row.id,
                    row.namespace,
                    row.vm_name,
                    id
                );
                prune_old_snapshots(
                    Arc::clone(&state.vm_service),
                    cluster_id,
                    &row.namespace,
                    &row.vm_name,
                    row.retention_count,
                )
                .await;
            }
            Err(e) => {
                tracing::warn!(
                    "Scheduled snapshot failed for {}/{}: {}",
                    row.namespace,
                    row.vm_name,
                    e
                );
            }
        }
    }
    Ok(())
}

#[derive(sqlx::FromRow)]
struct ScheduleRow {
    id: String,
    vm_name: String,
    namespace: String,
    cron_expression: String,
    retention_count: i64,
    last_run: Option<String>,
    cluster_id: Option<String>,
}

/// Minimal cron: compare 5-field expression to "min hour dom month dow" (UTC).
fn cron_matches_minute(expr: &str, now_fields: &str) -> bool {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    let now: Vec<&str> = now_fields.split_whitespace().collect();
    if parts.len() < 5 || now.len() < 5 {
        return false;
    }
    for i in 0..5 {
        if parts[i] != "*" && parts[i] != now[i] {
            return false;
        }
    }
    true
}

async fn prune_old_snapshots(
    vm_service: Arc<VmService>,
    cluster_id: Option<&str>,
    namespace: &str,
    vm_name: &str,
    retention: i64,
) {
    if retention <= 0 {
        return;
    }
    let keep = retention as usize;
    match vm_service
        .list_snapshots(cluster_id, namespace, vm_name)
        .await
    {
        Ok(snaps) if snaps.len() > keep => {
            for snap in snaps.into_iter().skip(keep) {
                let Some(name) = snap.metadata.name else {
                    continue;
                };
                if let Err(e) = vm_service
                    .delete_snapshot(cluster_id, namespace, &name)
                    .await
                {
                    tracing::warn!(
                        "Failed to prune snapshot {} for {}/{}: {}",
                        name,
                        namespace,
                        vm_name,
                        e
                    );
                } else {
                    tracing::info!(
                        "Pruned snapshot {} for {}/{} (retention {})",
                        name,
                        namespace,
                        vm_name,
                        retention
                    );
                }
            }
        }
        Ok(_) => {}
        Err(e) => {
            tracing::warn!(
                "Failed to list snapshots for retention prune {}/{}: {}",
                namespace,
                vm_name,
                e
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::cron_matches_minute;

    #[test]
    fn cron_wildcard_matches() {
        let now = "30 14 18 05 1";
        assert!(cron_matches_minute("* * * * *", now));
    }

    #[test]
    fn cron_specific_minute() {
        let now = "30 14 18 05 1";
        assert!(cron_matches_minute("30 14 18 05 1", now));
        assert!(!cron_matches_minute("0 14 18 05 1", now));
    }
}
