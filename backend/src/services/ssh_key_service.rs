// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKey {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub public_key: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSshKeyRequest {
    pub name: String,
    pub public_key: String,
}

pub struct SshKeyService {
    db: DbPool,
}

impl SshKeyService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    pub async fn list_for_user(&self, user_id: &str) -> Result<Vec<SshKey>> {
        let rows = sqlx::query_as::<_, SshKeyRow>(
            "SELECT id, user_id, name, public_key, created_at FROM ssh_keys WHERE user_id = ? ORDER BY name"
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list SSH keys: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn create(&self, user_id: &str, req: CreateSshKeyRequest) -> Result<SshKey> {
        if req.name.is_empty() || req.name.len() > 255 {
            return Err(AppError::ValidationError(
                "Key name must be 1-255 characters".to_string(),
            ));
        }
        if !req.public_key.starts_with("ssh-") && !req.public_key.starts_with("ecdsa-") {
            return Err(AppError::ValidationError(
                "Public key must start with ssh- or ecdsa-".to_string(),
            ));
        }

        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        sqlx::query(
            "INSERT INTO ssh_keys (id, user_id, name, public_key, created_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(user_id)
        .bind(&req.name)
        .bind(&req.public_key)
        .bind(&now_str)
        .execute(&self.db)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE") {
                AppError::Conflict(format!("SSH key '{}' already exists for this user", req.name))
            } else {
                AppError::Internal(format!("Failed to create SSH key: {}", e))
            }
        })?;

        Ok(SshKey {
            id,
            user_id: user_id.to_string(),
            name: req.name,
            public_key: req.public_key,
            created_at: now,
        })
    }

    pub async fn delete(&self, user_id: &str, key_id: &str) -> Result<()> {
        let result = sqlx::query("DELETE FROM ssh_keys WHERE id = ? AND user_id = ?")
            .bind(key_id)
            .bind(user_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("SSH key not found".to_string()));
        }
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct SshKeyRow {
    id: String,
    user_id: String,
    name: String,
    public_key: String,
    created_at: String,
}

impl From<SshKeyRow> for SshKey {
    fn from(r: SshKeyRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            name: r.name,
            public_key: r.public_key,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}
