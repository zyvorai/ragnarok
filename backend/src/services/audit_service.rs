// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use chrono::{DateTime, Utc};
use serde::Serialize;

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
    /// Unused for request-derived entries; kept for the existing column.
    #[serde(default)]
    pub duration_ms: Option<i64>,
}

#[derive(Clone)]
pub struct AuditService {
    db: DbPool,
}

impl AuditService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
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
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)"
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
                "DELETE FROM audit_log WHERE id IN (SELECT id FROM audit_log ORDER BY timestamp ASC LIMIT $1)"
            )
            .bind(delete_count)
            .execute(&self.db)
            .await
            {
                tracing::warn!("Failed to trim audit log: {}", e);
            }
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
             FROM audit_log ORDER BY timestamp DESC LIMIT $1 OFFSET $2"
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
