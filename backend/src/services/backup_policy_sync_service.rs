// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::time::Duration;

use sqlx::FromRow;

use crate::error::Result;
use crate::services::leader_election::LeaderElector;
use crate::services::velero_service::VeleroService;
use crate::AppState;

#[derive(FromRow)]
struct PolicyRow {
    id: String,
    name: String,
    vm_selector: String,
    namespace: String,
    schedule_cron: String,
    retention_days: i64,
    enabled: i32,
    velero_schedule_name: Option<String>,
}

pub async fn run_backup_policy_sync_worker(state: AppState, leader: LeaderElector) {
    loop {
        tokio::time::sleep(Duration::from_secs(300)).await;
        if !leader.is_leader().await {
            tracing::debug!("Skipping backup policy sync (not leader)");
            continue;
        }
        if let Err(e) = sync_all(&state).await {
            tracing::warn!("Backup policy → Velero schedule sync failed: {}", e);
        }
    }
}

pub async fn sync_all(state: &AppState) -> Result<()> {
    let rows = sqlx::query_as::<_, PolicyRow>(
        "SELECT id, name, vm_selector, namespace, schedule_cron, retention_days, enabled, velero_schedule_name FROM backup_policies",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

    let client = state.cluster_manager.get_client(None).await?;
    let velero_ns = state.config.velero_namespace.clone();

    let count = rows.len();
    for p in rows {
        let schedule_name = p
            .velero_schedule_name
            .clone()
            .unwrap_or_else(|| format!("ragnarok-policy-{}", sanitize(&p.name)));

        if p.enabled == 0 {
            let _ =
                VeleroService::delete_schedule(client.clone(), &velero_ns, &schedule_name).await;
            continue;
        }

        let ns = vec![p.namespace.clone()];
        let selector = if p.vm_selector.is_empty() {
            None
        } else {
            Some(p.vm_selector.as_str())
        };

        VeleroService::upsert_schedule(
            client.clone(),
            &velero_ns,
            &schedule_name,
            &p.schedule_cron,
            &ns,
            selector,
            p.retention_days * 24,
        )
        .await?;

        let _ = sqlx::query("UPDATE backup_policies SET velero_schedule_name = ? WHERE id = ?")
            .bind(&schedule_name)
            .bind(&p.id)
            .execute(&state.db)
            .await;
    }

    tracing::debug!("Synced {} backup policies to Velero schedules", count);
    Ok(())
}

fn sanitize(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}
