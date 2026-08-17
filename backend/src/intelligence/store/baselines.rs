// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Per-VM metric baseline storage and learning.

use crate::db::DbPool;
use crate::error::Result;
use crate::services::metrics_service::MetricsService;

pub struct BaselineStore;

impl BaselineStore {
    pub async fn update_vm_baselines(
        db: &DbPool,
        metrics: &MetricsService,
        vm_id: &str,
        vm_name: &str,
    ) -> Result<()> {
        let m = match metrics.get_vm_metrics(vm_name).await {
            Ok(m) => m,
            Err(_) => return Ok(()),
        };

        for (metric, value) in [
            ("cpu_percent", m.cpu_usage_percent),
            (
                "memory_percent",
                if m.memory_total_bytes > 0 {
                    (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
                } else {
                    0.0
                },
            ),
        ] {
            Self::upsert_baseline(db, vm_id, metric, value).await?;
        }
        Ok(())
    }

    async fn upsert_baseline(db: &DbPool, vm_id: &str, metric: &str, value: f64) -> Result<()> {
        #[derive(sqlx::FromRow)]
        struct Row {
            mean_value: f64,
            std_value: f64,
            sample_count: i64,
        }

        let existing = sqlx::query_as::<_, Row>(
            "SELECT mean_value, std_value, sample_count FROM intelligence_baselines
             WHERE vm_id = ? AND metric = ? AND window_hours = 24",
        )
        .bind(vm_id)
        .bind(metric)
        .fetch_optional(db)
        .await
        .map_err(|e| crate::error::AppError::Internal(format!("Baseline read: {}", e)))?;

        let (mean, std, count) = if let Some(r) = existing {
            let n = r.sample_count as f64 + 1.0;
            let new_mean = r.mean_value + (value - r.mean_value) / n;
            let variance = r.std_value.powi(2) + (value - r.mean_value) * (value - new_mean);
            let new_std = (variance / n).sqrt().max(1.0);
            (new_mean, new_std, r.sample_count + 1)
        } else {
            (value, 5.0, 1)
        };

        sqlx::query(
            "INSERT INTO intelligence_baselines (vm_id, metric, window_hours, mean_value, std_value, sample_count, updated_at)
             VALUES (?, ?, 24, ?, ?, ?, datetime('now'))
             ON CONFLICT(vm_id, metric, window_hours) DO UPDATE SET
               mean_value = excluded.mean_value,
               std_value = excluded.std_value,
               sample_count = excluded.sample_count,
               updated_at = datetime('now')",
        )
        .bind(vm_id)
        .bind(metric)
        .bind(mean)
        .bind(std)
        .bind(count)
        .execute(db)
        .await
        .map_err(|e| crate::error::AppError::Internal(format!("Baseline write: {}", e)))?;

        Ok(())
    }

    pub async fn get_baseline(
        db: &DbPool,
        vm_id: &str,
        metric: &str,
    ) -> Result<Option<(f64, f64)>> {
        #[derive(sqlx::FromRow)]
        struct Row {
            mean_value: f64,
            std_value: f64,
        }
        let row = sqlx::query_as::<_, Row>(
            "SELECT mean_value, std_value FROM intelligence_baselines
             WHERE vm_id = ? AND metric = ? AND window_hours = 24",
        )
        .bind(vm_id)
        .bind(metric)
        .fetch_optional(db)
        .await
        .map_err(|e| crate::error::AppError::Internal(format!("Baseline get: {}", e)))?;
        Ok(row.map(|r| (r.mean_value, r.std_value)))
    }
}
