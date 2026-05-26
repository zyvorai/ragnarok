// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Database connection helper (SQLite or PostgreSQL).

use sqlx::{Any, Pool};

use crate::error::{AppError, Result};

pub type DbPool = Pool<Any>;

pub fn is_postgres_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("postgres://") || u.starts_with("postgresql://")
}

pub async fn connect_and_migrate(database_url: &str) -> Result<DbPool> {
    sqlx::any::install_default_drivers();
    let pool = Pool::<Any>::connect(database_url)
        .await
        .map_err(|e| AppError::Internal(format!("Database connect failed: {}", e)))?;

    if is_postgres_url(database_url) {
        sqlx::migrate!("./migrations_postgres")
            .run(&pool)
            .await
            .map_err(|e| AppError::Internal(format!("Postgres migrations failed: {}", e)))?;
        tracing::info!("PostgreSQL connected and migrated");
    } else {
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| AppError::Internal(format!("SQLite migrations failed: {}", e)))?;
        tracing::info!("SQLite connected and migrated");
    }

    Ok(pool)
}
