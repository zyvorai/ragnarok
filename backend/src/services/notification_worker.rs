// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::collections::HashSet;
use std::time::Duration;

use sqlx::FromRow;

use crate::services::incident_service::IncidentService;
use crate::services::notification_service::NotificationService;
use crate::AppState;

#[derive(FromRow)]
struct SentRow {
    incident_id: String,
}

/// Background worker: polls for incidents and dispatches webhook notifications.
pub async fn run_notification_worker(state: AppState) {
    let incident_service = IncidentService::new(state.cluster_manager.clone());
    loop {
        tokio::time::sleep(Duration::from_secs(90)).await;
        if let Err(e) = tick(&state, &incident_service).await {
            tracing::warn!("Notification worker tick failed: {}", e);
        }
    }
}

async fn tick(state: &AppState, incident_service: &IncidentService) -> crate::error::Result<()> {
    let report = incident_service
        .detect_incidents(None, crate::namespace_scope::NamespaceScope::ClusterWide)
        .await?;

    if report.active_incidents.is_empty() {
        return Ok(());
    }

    let already_sent: HashSet<String> =
        sqlx::query_as::<_, SentRow>("SELECT incident_id FROM notification_sent")
            .fetch_all(&state.db)
            .await
            .map_err(|e| crate::error::AppError::Internal(e.to_string()))?
            .into_iter()
            .map(|r| r.incident_id)
            .collect();

    let new_incidents: Vec<_> = report
        .active_incidents
        .iter()
        .filter(|i| !already_sent.contains(&i.id))
        .cloned()
        .collect();

    if new_incidents.is_empty() {
        return Ok(());
    }

    NotificationService::notify_incidents(&state.db, &new_incidents).await?;

    let now = chrono::Utc::now().to_rfc3339();
    for inc in &new_incidents {
        let _ = sqlx::query(
            "INSERT INTO notification_sent (incident_id, sent_at) VALUES (?, ?)
             ON CONFLICT(incident_id) DO NOTHING",
        )
        .bind(&inc.id)
        .bind(&now)
        .execute(&state.db)
        .await;
    }

    tracing::info!(
        "Notification worker dispatched {} new incident(s)",
        new_incidents.len()
    );

    Ok(())
}
