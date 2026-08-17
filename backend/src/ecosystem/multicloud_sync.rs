// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phases 31–33 — persisted cloud inventory sync (env, POST body, optional proxy URL).

use reqwest::Client as HttpClient;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::ecosystem::phase31_40::{CloudConnectorInventory, CloudInstanceRow};
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncRequest {
    pub provider: String,
    pub instances: Vec<CloudInstanceRow>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncResult {
    pub provider: String,
    pub instance_count: u32,
    pub synced_at: String,
    pub source: String,
}

pub async fn sync_inventory(db: &DbPool, req: CloudSyncRequest) -> Result<CloudSyncResult> {
    let provider = req.provider.to_lowercase();
    if !matches!(provider.as_str(), "aws" | "azure" | "gcp") {
        return Err(AppError::ValidationError(
            "provider must be aws, azure, or gcp".into(),
        ));
    }
    let source = req.source.unwrap_or_else(|| "api".into());
    let json =
        serde_json::to_string(&req.instances).map_err(|e| AppError::Internal(e.to_string()))?;
    let id = Uuid::new_v4().to_string();
    let count = req.instances.len() as i64;
    sqlx::query(
        "INSERT INTO cloud_inventory_snapshots (id, provider, instances_json, instance_count, source) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&provider)
    .bind(&json)
    .bind(count)
    .bind(&source)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(CloudSyncResult {
        provider,
        instance_count: count as u32,
        synced_at: chrono::Utc::now().to_rfc3339(),
        source,
    })
}

pub async fn sync_from_env(db: &DbPool) -> Result<Vec<CloudSyncResult>> {
    let mut out = Vec::new();
    for (provider, key) in [
        ("aws", "RAGNAROK_AWS_INSTANCES_JSON"),
        ("azure", "RAGNAROK_AZURE_INSTANCES_JSON"),
        ("gcp", "RAGNAROK_GCP_INSTANCES_JSON"),
    ] {
        if let Ok(raw) = std::env::var(key) {
            if raw.trim().is_empty() {
                continue;
            }
            if let Ok(instances) = serde_json::from_str::<Vec<CloudInstanceRow>>(&raw) {
                out.push(
                    sync_inventory(
                        db,
                        CloudSyncRequest {
                            provider: provider.into(),
                            instances,
                            source: Some("env".into()),
                        },
                    )
                    .await?,
                );
            }
        }
    }
    Ok(out)
}

pub async fn sync_from_proxy(db: &DbPool, provider: &str) -> Result<Option<CloudSyncResult>> {
    let url_key = format!("RAGNAROK_{}_SYNC_URL", provider.to_uppercase());
    let url = match std::env::var(&url_key)
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        Some(u) => u,
        None => return Ok(None),
    };
    let client = HttpClient::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("cloud sync proxy: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "cloud sync proxy HTTP {}",
            resp.status()
        )));
    }
    let instances: Vec<CloudInstanceRow> = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("cloud sync parse: {e}")))?;
    Ok(Some(
        sync_inventory(
            db,
            CloudSyncRequest {
                provider: provider.into(),
                instances,
                source: Some("proxy".into()),
            },
        )
        .await?,
    ))
}

async fn log_live_sync(
    db: &DbPool,
    provider: &str,
    method: &str,
    instance_count: i32,
    status: &str,
    detail: Value,
) -> Result<()> {
    let id = Uuid::new_v4().to_string();
    let detail_json = detail.to_string();
    sqlx::query(
        "INSERT INTO multicloud_live_sync_log (id, provider, method, instance_count, status, detail_json) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(provider)
    .bind(method)
    .bind(instance_count)
    .bind(status)
    .bind(&detail_json)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

/// Live inventory pull via configured proxy URLs with audit log (phases 31–35).
pub async fn sync_live_all(db: &DbPool) -> Result<Vec<CloudSyncResult>> {
    let mut out = Vec::new();
    for provider in ["aws", "azure", "gcp"] {
        match sync_from_proxy(db, provider).await {
            Ok(Some(result)) => {
                let _ = log_live_sync(
                    db,
                    provider,
                    "proxy",
                    result.instance_count as i32,
                    "ok",
                    json!({ "source": result.source, "syncedAt": result.synced_at }),
                )
                .await;
                out.push(result);
            }
            Ok(None) => {
                let _ = log_live_sync(
                    db,
                    provider,
                    "proxy",
                    0,
                    "skipped",
                    json!({ "reason": "sync url not configured", "provider": provider }),
                )
                .await;
            }
            Err(e) => {
                let _ = log_live_sync(
                    db,
                    provider,
                    "proxy",
                    0,
                    "error",
                    json!({ "error": e.to_string() }),
                )
                .await;
            }
        }
    }
    out.extend(sync_from_env(db).await?);
    Ok(out)
}

pub async fn load_provider_inventory(
    db: &DbPool,
    provider: &str,
    region_key: &str,
    json_key: &str,
) -> CloudConnectorInventory {
    let region = std::env::var(region_key)
        .ok()
        .filter(|v| !v.trim().is_empty());
    let latest = sqlx::query_as::<_, (String, i64, String, String)>(
        "SELECT instances_json, instance_count, source, synced_at FROM cloud_inventory_snapshots WHERE provider = ? ORDER BY synced_at DESC LIMIT 1",
    )
    .bind(provider)
    .fetch_optional(db)
    .await
    .ok()
    .flatten();

    let (instances, sync_state, _source_label) =
        if let Some((json, _count, source, synced_at)) = latest {
            let parsed: Vec<CloudInstanceRow> = serde_json::from_str(&json).unwrap_or_default();
            (parsed, format!("synced:{source}@{synced_at}"), Some(source))
        } else {
            let env_instances = std::env::var(json_key)
                .ok()
                .and_then(|raw| serde_json::from_str::<Vec<CloudInstanceRow>>(&raw).ok())
                .unwrap_or_default();
            let state = if env_instances.is_empty() {
                "not_synced".into()
            } else {
                "env_only".into()
            };
            (env_instances, state, None)
        };

    let enabled = region.is_some() || !instances.is_empty() || _source_label.is_some();
    CloudConnectorInventory {
        provider: provider.into(),
        enabled,
        region,
        instances: instances.clone(),
        sync_state: if instances.is_empty() && !enabled {
            "disabled".into()
        } else if instances.is_empty() {
            "configured".into()
        } else {
            sync_state
        },
        hint: format!(
            "POST /platform/multicloud/sync or set {json_key}; optional RAGNAROK_{}_SYNC_URL for live pull",
            provider.to_uppercase()
        ),
    }
}
