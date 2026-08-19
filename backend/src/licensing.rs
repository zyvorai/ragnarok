// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Keyless 30-day trial + license-key gating.
//!
//! With no `RAGNAROK_LICENSE_KEY` (Helm: `license.key` / `license.existingSecret`) set,
//! the deployment runs fully for [`TRIAL_DAYS`] from its first startup. The start of that
//! window is recorded once in `license_state` (a single row, created lazily on first
//! check) so it survives pod restarts and redeploys -- only a fresh database resets it.
//! Once the window elapses without a key, [`require_active_license`](crate::middleware)
//! blocks authenticated API access until one is set.

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::db::DbPool;
use crate::error::{AppError, Result};

pub const TRIAL_DAYS: i64 = 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatus {
    /// A non-empty license key is configured.
    pub licensed: bool,
    /// No key, and still inside the trial window.
    pub trial_active: bool,
    /// No key, and the trial window has elapsed.
    pub trial_expired: bool,
    /// Whole days left in the trial (0 once expired; meaningless once `licensed`).
    pub trial_days_remaining: i64,
    pub first_seen_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct FirstSeenRow {
    first_seen_at: String,
}

async fn first_seen_at(db: &DbPool) -> Result<DateTime<Utc>> {
    if let Some(row) =
        sqlx::query_as::<_, FirstSeenRow>("SELECT first_seen_at FROM license_state WHERE id = 1")
            .fetch_optional(db)
            .await
            .map_err(AppError::DatabaseError)?
    {
        return DateTime::parse_from_rfc3339(&row.first_seen_at)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|e| AppError::Internal(format!("corrupt license_state row: {e}")));
    }

    let now = Utc::now();
    // Two instances racing here both land on the same first_seen_at in practice (single
    // replica writes at startup); a duplicate insert just loses the race harmlessly since
    // nothing else has been recorded to roll back.
    sqlx::query("INSERT INTO license_state (id, first_seen_at) VALUES (1, ?)")
        .bind(now.to_rfc3339())
        .execute(db)
        .await
        .map_err(AppError::DatabaseError)?;
    Ok(now)
}

pub async fn status(db: &DbPool, license_key: &Option<String>) -> Result<LicenseStatus> {
    let licensed = license_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());
    let first_seen_at = first_seen_at(db).await?;
    let elapsed_days = (Utc::now() - first_seen_at).num_days().max(0);
    let trial_days_remaining = (TRIAL_DAYS - elapsed_days).max(0);
    let trial_expired = !licensed && elapsed_days >= TRIAL_DAYS;

    Ok(LicenseStatus {
        licensed,
        trial_active: !licensed && !trial_expired,
        trial_expired,
        trial_days_remaining,
        first_seen_at,
    })
}
