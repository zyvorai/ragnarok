// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::db::DbPool;
use kube::Client;
use tokio::sync::RwLock;

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::kube::{create_client, create_client_from_path};

struct CachedClient {
    client: Client,
    loaded_at: Instant,
}

/// Resolves Kubernetes clients for the default cluster and registered multi-cluster entries.
#[derive(Clone)]
pub struct ClusterManager {
    db: DbPool,
    default_kubeconfig: Option<String>,
    cache: Arc<RwLock<HashMap<String, CachedClient>>>,
    ttl: Duration,
}

impl ClusterManager {
    pub fn new(db: DbPool, config: &Config) -> Self {
        Self {
            db,
            default_kubeconfig: config.kube_config_path.clone(),
            cache: Arc::new(RwLock::new(HashMap::new())),
            ttl: Duration::from_secs(300),
        }
    }

    /// Invalidate cached client after cluster registration changes.
    pub async fn invalidate(&self, cluster_id: Option<&str>) {
        let mut cache = self.cache.write().await;
        match cluster_id {
            Some(id) => {
                cache.remove(id);
            }
            None => cache.clear(),
        }
    }

    /// Resolve a Kubernetes client. `cluster_id` None uses default kubeconfig / in-cluster config.
    pub async fn get_client(&self, cluster_id: Option<&str>) -> Result<Client> {
        let cluster_id = cluster_id.filter(|s| !s.is_empty());

        let Some(id) = cluster_id else {
            return self.default_client().await;
        };

        {
            let cache = self.cache.read().await;
            if let Some(entry) = cache.get(id) {
                if entry.loaded_at.elapsed() < self.ttl {
                    return Ok(entry.client.clone());
                }
            }
        }

        let row = sqlx::query_as::<_, ClusterRow>(
            "SELECT id, kubeconfig_path, is_default FROM clusters WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load cluster: {}", e)))?;

        let row = row.ok_or_else(|| AppError::NotFound(format!("Cluster '{}' not found", id)))?;

        let client = if let Some(ref path) = row.kubeconfig_path {
            if path.is_empty() {
                return Err(AppError::ValidationError(format!(
                    "Cluster '{}' has no kubeconfig_path configured",
                    id
                )));
            }
            create_client_from_path(path).await?
        } else if row.is_default != 0 {
            self.default_client().await?
        } else {
            return Err(AppError::ValidationError(format!(
                "Cluster '{}' requires kubeconfig_path or is_default flag",
                id
            )));
        };

        let mut cache = self.cache.write().await;
        cache.insert(
            id.to_string(),
            CachedClient {
                client: client.clone(),
                loaded_at: Instant::now(),
            },
        );
        Ok(client)
    }

    /// Filesystem path to kubeconfig for virtctl / external tools (None = use default kubeconfig search path).
    pub async fn kubeconfig_path(&self, cluster_id: Option<&str>) -> Result<Option<String>> {
        let cluster_id = cluster_id.filter(|s| !s.is_empty());
        let Some(id) = cluster_id else {
            return Ok(self.default_kubeconfig.clone());
        };

        let row = sqlx::query_as::<_, ClusterRow>(
            "SELECT id, kubeconfig_path, is_default FROM clusters WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load cluster: {}", e)))?;

        let row = row.ok_or_else(|| AppError::NotFound(format!("Cluster '{}' not found", id)))?;

        if let Some(ref path) = row.kubeconfig_path {
            if !path.is_empty() {
                return Ok(Some(path.clone()));
            }
        }
        if row.is_default != 0 {
            return Ok(self.default_kubeconfig.clone());
        }
        Ok(None)
    }

    async fn default_client(&self) -> Result<Client> {
        const DEFAULT_KEY: &str = "__default__";
        {
            let cache = self.cache.read().await;
            if let Some(entry) = cache.get(DEFAULT_KEY) {
                if entry.loaded_at.elapsed() < self.ttl {
                    return Ok(entry.client.clone());
                }
            }
        }

        let client = if let Some(ref path) = self.default_kubeconfig {
            create_client_from_path(path).await?
        } else {
            create_client().await?
        };

        let mut cache = self.cache.write().await;
        cache.insert(
            DEFAULT_KEY.to_string(),
            CachedClient {
                client: client.clone(),
                loaded_at: Instant::now(),
            },
        );
        Ok(client)
    }
}

#[derive(sqlx::FromRow)]
struct ClusterRow {
    // Selected for the FromRow column mapping (query selects `id`); never read directly —
    // callers already have the id they queried by.
    #[allow(dead_code)]
    id: String,
    kubeconfig_path: Option<String>,
    is_default: i32,
}
