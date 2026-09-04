// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio::sync::broadcast;

/// Maximum number of audit entries to keep in the database.
const MAX_AUDIT_ENTRIES: i64 = 100_000;

#[derive(Debug, Clone, Serialize)]
pub struct AuditEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub username: String,
    pub role: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub method: String,
    pub path: String,
    pub status_code: u16,
    pub request_id: Option<String>,
    /// Set for session-shaped events (console connect/disconnect); `None` for
    /// ordinary request/mutation-derived entries.
    #[serde(default)]
    pub duration_ms: Option<i64>,
}

#[derive(Clone)]
pub struct AuditService {
    db: DbPool,
    event_tx: Option<broadcast::Sender<crate::SseEvent>>,
}

impl AuditService {
    pub fn new(db: DbPool) -> Self {
        Self { db, event_tx: None }
    }

    pub fn with_event_tx(mut self, tx: broadcast::Sender<crate::SseEvent>) -> Self {
        self.event_tx = Some(tx);
        self
    }

    pub async fn log(&self, entry: AuditEntry) {
        tracing::info!(
            audit = true,
            user = %entry.username,
            action = %entry.action,
            resource = %entry.resource_id,
            status = entry.status_code,
            "AUDIT: {} {} {}/{}",
            entry.username,
            entry.action,
            entry.resource_type,
            entry.resource_id
        );

        let timestamp = entry.timestamp.to_rfc3339();
        let status_code = entry.status_code as i32;

        if let Err(e) = sqlx::query(
            "INSERT INTO audit_log (id, timestamp, username, role, action, resource_type, resource_id, method, path, status_code, request_id, duration_ms)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&entry.id)
        .bind(&timestamp)
        .bind(&entry.username)
        .bind(&entry.role)
        .bind(&entry.action)
        .bind(&entry.resource_type)
        .bind(&entry.resource_id)
        .bind(&entry.method)
        .bind(&entry.path)
        .bind(status_code)
        .bind(&entry.request_id)
        .bind(entry.duration_ms)
        .execute(&self.db)
        .await
        {
            tracing::error!("Failed to persist audit entry: {}", e);
        }

        // Periodic cleanup: delete oldest entries when over limit
        let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_log")
            .fetch_one(&self.db)
            .await
            .unwrap_or(0);
        if count > MAX_AUDIT_ENTRIES {
            let delete_count = count - MAX_AUDIT_ENTRIES;
            if let Err(e) = sqlx::query(
                "DELETE FROM audit_log WHERE id IN (SELECT id FROM audit_log ORDER BY timestamp ASC LIMIT ?)"
            )
            .bind(delete_count)
            .execute(&self.db)
            .await
            {
                tracing::warn!("Failed to trim audit log: {}", e);
            }
        }

        // Push real-time event
        if let Some(ref tx) = self.event_tx {
            let _ = tx.send(crate::SseEvent::AuditAction {
                action: entry.action.clone(),
                resource: format!("{}/{}", entry.resource_type, entry.resource_id),
                username: entry.username.clone(),
            });
        }
    }

    pub async fn get_entries(&self, limit: usize, offset: usize) -> (Vec<AuditEntry>, usize) {
        let limit_i64 = limit as i64;
        let offset_i64 = offset as i64;

        // Get total count
        let total: usize = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_log")
            .fetch_one(&self.db)
            .await
            .unwrap_or(0) as usize;

        // Fetch page
        let rows = sqlx::query_as::<_, AuditRow>(
            "SELECT id, timestamp, username, role, action, resource_type, resource_id, method, path, status_code, request_id, duration_ms
             FROM audit_log ORDER BY timestamp DESC LIMIT ? OFFSET ?"
        )
        .bind(limit_i64)
        .bind(offset_i64)
        .fetch_all(&self.db)
        .await
        .unwrap_or_default();

        let entries = rows.into_iter().map(|r| r.into()).collect();
        (entries, total)
    }
}

#[derive(sqlx::FromRow)]
struct AuditRow {
    id: String,
    timestamp: String,
    username: String,
    role: String,
    action: String,
    resource_type: String,
    resource_id: String,
    method: String,
    path: String,
    status_code: i32,
    request_id: Option<String>,
    duration_ms: Option<i64>,
}

impl From<AuditRow> for AuditEntry {
    fn from(r: AuditRow) -> Self {
        Self {
            id: r.id,
            timestamp: chrono::DateTime::parse_from_rfc3339(&r.timestamp)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            username: r.username,
            role: r.role,
            action: r.action,
            resource_type: r.resource_type,
            resource_id: r.resource_id,
            method: r.method,
            path: r.path,
            status_code: r.status_code as u16,
            request_id: r.request_id,
            duration_ms: r.duration_ms,
        }
    }
}
