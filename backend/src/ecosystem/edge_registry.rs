// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phase 28 — DB-backed edge cluster registry.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::confidential::runtime_pool::list_runtime_pools;
use crate::db::DbPool;
use crate::ecosystem::engines::EdgeClusterRegistry;
use crate::error::{AppError, Result};
use kube::Client;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeClusterRow {
    pub id: String,
    pub name: String,
    pub region: String,
    pub latency_ms: u32,
    pub pools_ready: u32,
    pub endpoint_url: Option<String>,
    pub registered_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterEdgeClusterRequest {
    pub name: String,
    pub region: String,
    pub latency_ms: Option<u32>,
    pub endpoint_url: Option<String>,
}

pub async fn list_edge_clusters(db: &DbPool) -> Result<Vec<EdgeClusterRow>> {
    seed_from_env_if_empty(db).await?;
    let rows = sqlx::query_as::<_, (String, String, String, i64, i64, Option<String>, String)>(
        "SELECT id, name, region, latency_ms, pools_ready, endpoint_url, registered_at FROM edge_clusters ORDER BY name ASC",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(rows
        .into_iter()
        .map(
            |(id, name, region, latency_ms, pools_ready, endpoint_url, registered_at)| {
                EdgeClusterRow {
                    id,
                    name,
                    region,
                    latency_ms: latency_ms as u32,
                    pools_ready: pools_ready as u32,
                    endpoint_url,
                    registered_at,
                }
            },
        )
        .collect())
}

pub async fn register_edge_cluster(
    db: &DbPool,
    req: RegisterEdgeClusterRequest,
) -> Result<EdgeClusterRow> {
    if req.name.trim().is_empty() {
        return Err(AppError::ValidationError("name is required".into()));
    }
    let id = Uuid::new_v4().to_string();
    let latency = req.latency_ms.unwrap_or(50) as i64;
    sqlx::query(
        "INSERT INTO edge_clusters (id, name, region, latency_ms, endpoint_url) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(req.name.trim())
    .bind(req.region.trim())
    .bind(latency)
    .bind(req.endpoint_url.as_deref())
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(EdgeClusterRow {
        id,
        name: req.name.trim().into(),
        region: req.region.trim().into(),
        latency_ms: req.latency_ms.unwrap_or(50),
        pools_ready: 0,
        endpoint_url: req.endpoint_url,
        registered_at: chrono::Utc::now().to_rfc3339(),
    })
}

async fn seed_from_env_if_empty(db: &DbPool) -> Result<()> {
    let count: i64 = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM edge_clusters")
        .fetch_one(db)
        .await
        .map(|(c,)| c)
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    let raw = std::env::var("RAGNAROK_EDGE_SITES").unwrap_or_default();
    if raw.trim().is_empty() {
        return Ok(());
    }
    for part in raw.split(',') {
        let mut it = part.split(':');
        let Some(name) = it.next().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let region = it.next().unwrap_or("unknown").trim();
        let latency_ms = it.next().and_then(|v| v.parse().ok()).unwrap_or(50);
        let id = Uuid::new_v4().to_string();
        let latency = latency_ms as i64;
        let _ = sqlx::query(
            "INSERT INTO edge_clusters (id, name, region, latency_ms) VALUES (?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(name)
        .bind(region)
        .bind(latency)
        .execute(db)
        .await;
    }
    Ok(())
}

pub async fn edge_cluster_registry(
    db: &DbPool,
    client: Option<Client>,
) -> Result<EdgeClusterRegistry> {
    let rows = list_edge_clusters(db).await?;
    let pools = list_runtime_pools(client).await;
    let pool_ready = pools
        .iter()
        .filter(|p| p.status.phase == "Ready" || p.status.ready_nodes > 0)
        .count() as u32;

    Ok(EdgeClusterRegistry {
        sites: rows
            .into_iter()
            .map(|r| crate::ecosystem::engines::EdgeSite {
                name: r.name,
                region: r.region,
                latency_ms: r.latency_ms,
                pools_ready: if r.pools_ready > 0 {
                    r.pools_ready
                } else {
                    pool_ready
                },
            })
            .collect(),
    })
}
