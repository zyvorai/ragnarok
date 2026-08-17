// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use uuid::Uuid;

use crate::config::Config;
use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::zeus::crypto::{decrypt_secret, encrypt_secret, mask_api_key};
use crate::zeus::providers::ProviderConfig;
use crate::zeus::types::{
    CreateModelRequest, CreateProviderRequest, ProviderKind, UpdateProviderRequest, ZeusModelRow,
    ZeusProviderRow,
};

pub struct ProviderRegistry;

impl ProviderRegistry {
    pub async fn count_providers(db: &DbPool) -> Result<i64> {
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM zeus_providers")
            .fetch_one(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(row.0)
    }

    pub async fn bootstrap_from_env(db: &DbPool, config: &Config, created_by: &str) -> Result<()> {
        if Self::count_providers(db).await? > 0 {
            return Ok(());
        }
        let Some(api_key) = config.openai_api_key.as_ref() else {
            return Ok(());
        };
        let req = CreateProviderRequest {
            name: "OpenAI (env)".to_string(),
            kind: "openai".to_string(),
            endpoint: config.openai_base_url.clone(),
            api_key: Some(api_key.clone()),
            org_id: None,
            deployment_name: None,
            enabled: true,
            models: vec![CreateModelRequest {
                model_name: config
                    .openai_model
                    .clone()
                    .unwrap_or_else(|| "gpt-4o-mini".to_string()),
                display_name: Some("GPT-4o Mini".to_string()),
                capabilities: vec!["code".to_string(), "fast".to_string()],
                enabled: true,
                is_default: true,
            }],
        };
        Self::create_provider(db, config, created_by, req).await?;
        tracing::info!("Zeus: bootstrapped default OpenAI provider from OPENAI_API_KEY");
        Ok(())
    }

    pub async fn list_providers(db: &DbPool, jwt_secret: &str) -> Result<Vec<ZeusProviderRow>> {
        let rows = sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, Option<String>, Option<String>, i64, String, String, String)>(
            "SELECT id, name, kind, endpoint, api_key_enc, org_id, deployment_name, enabled, created_by, created_at, updated_at FROM zeus_providers ORDER BY created_at",
        )
        .fetch_all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let masked =
                    r.4.as_ref()
                        .and_then(|enc| decrypt_secret(enc, jwt_secret).map(|k| mask_api_key(&k)));
                ZeusProviderRow {
                    id: r.0,
                    name: r.1,
                    kind: r.2,
                    endpoint: r.3,
                    org_id: r.5,
                    deployment_name: r.6,
                    enabled: r.7 != 0,
                    created_by: r.8,
                    created_at: r.9,
                    updated_at: r.10,
                    api_key_masked: masked,
                    health: None,
                }
            })
            .collect())
    }

    pub async fn get_provider(db: &DbPool, id: &str, jwt_secret: &str) -> Result<ZeusProviderRow> {
        Self::list_providers(db, jwt_secret)
            .await?
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Provider {} not found", id)))
    }

    pub async fn get_provider_config(
        db: &DbPool,
        id: &str,
        jwt_secret: &str,
    ) -> Result<ProviderConfig> {
        let row = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, Option<String>, Option<String>, i64)>(
            "SELECT id, kind, endpoint, api_key_enc, org_id, deployment_name, enabled FROM zeus_providers WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Provider {} not found", id)))?;

        if row.6 == 0 {
            return Err(AppError::ValidationError("Provider is disabled".into()));
        }

        let kind = ProviderKind::parse(&row.1)
            .ok_or_else(|| AppError::Internal(format!("Unknown provider kind: {}", row.1)))?;
        let api_key = row
            .3
            .as_ref()
            .and_then(|enc| decrypt_secret(enc, jwt_secret));

        Ok(ProviderConfig {
            id: row.0,
            kind,
            endpoint: row.2,
            api_key,
            org_id: row.4,
            deployment_name: row.5,
        })
    }

    pub async fn create_provider(
        db: &DbPool,
        config: &Config,
        created_by: &str,
        req: CreateProviderRequest,
    ) -> Result<ZeusProviderRow> {
        if ProviderKind::parse(&req.kind).is_none() {
            return Err(AppError::ValidationError(format!(
                "Invalid provider kind: {}",
                req.kind
            )));
        }
        let id = Uuid::new_v4().to_string();
        let api_key_enc = req
            .api_key
            .as_ref()
            .map(|k| encrypt_secret(k, &config.jwt_secret));

        sqlx::query(
            "INSERT INTO zeus_providers (id, name, kind, endpoint, api_key_enc, org_id, deployment_name, enabled, created_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&req.name)
        .bind(&req.kind)
        .bind(&req.endpoint)
        .bind(&api_key_enc)
        .bind(&req.org_id)
        .bind(&req.deployment_name)
        .bind(if req.enabled { 1 } else { 0 })
        .bind(created_by)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        for model in req.models {
            Self::insert_model(db, &id, &model).await?;
        }

        Self::get_provider(db, &id, &config.jwt_secret).await
    }

    async fn insert_model(
        db: &DbPool,
        provider_id: &str,
        model: &CreateModelRequest,
    ) -> Result<()> {
        let id = Uuid::new_v4().to_string();
        let caps = serde_json::to_string(&model.capabilities).unwrap_or_else(|_| "[]".into());
        sqlx::query(
            "INSERT INTO zeus_models (id, provider_id, model_name, display_name, capabilities_json, enabled, is_default) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(provider_id)
        .bind(&model.model_name)
        .bind(model.display_name.as_deref().unwrap_or(&model.model_name))
        .bind(&caps)
        .bind(if model.enabled { 1 } else { 0 })
        .bind(if model.is_default { 1 } else { 0 })
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    pub async fn update_provider(
        db: &DbPool,
        config: &Config,
        id: &str,
        req: UpdateProviderRequest,
    ) -> Result<ZeusProviderRow> {
        let existing = Self::get_provider(db, id, &config.jwt_secret).await?;
        let name = req.name.unwrap_or(existing.name);
        let endpoint = req.endpoint.or(existing.endpoint);
        let org_id = req.org_id.or(existing.org_id);
        let deployment_name = req.deployment_name.or(existing.deployment_name);
        let enabled = req.enabled.unwrap_or(existing.enabled);

        let api_key_enc = if let Some(key) = req.api_key {
            Some(encrypt_secret(&key, &config.jwt_secret))
        } else {
            sqlx::query_as::<_, (Option<String>,)>(
                "SELECT api_key_enc FROM zeus_providers WHERE id = ?",
            )
            .bind(id)
            .fetch_one(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .0
        };

        sqlx::query(
            "UPDATE zeus_providers SET name = ?, endpoint = ?, api_key_enc = ?, org_id = ?, deployment_name = ?, enabled = ?, updated_at = datetime('now') WHERE id = ?",
        )
        .bind(&name)
        .bind(&endpoint)
        .bind(&api_key_enc)
        .bind(&org_id)
        .bind(&deployment_name)
        .bind(if enabled { 1 } else { 0 })
        .bind(id)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::get_provider(db, id, &config.jwt_secret).await
    }

    pub async fn delete_provider(db: &DbPool, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM zeus_providers WHERE id = ?")
            .bind(id)
            .execute(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    pub async fn list_models(db: &DbPool, provider_id: Option<&str>) -> Result<Vec<ZeusModelRow>> {
        let rows = if let Some(pid) = provider_id {
            sqlx::query_as::<_, (String, String, String, String, String, i64, i64, String)>(
                "SELECT id, provider_id, model_name, display_name, capabilities_json, enabled, is_default, created_at FROM zeus_models WHERE provider_id = ? ORDER BY display_name",
            )
            .bind(pid)
            .fetch_all(db)
            .await
        } else {
            sqlx::query_as::<_, (String, String, String, String, String, i64, i64, String)>(
                "SELECT id, provider_id, model_name, display_name, capabilities_json, enabled, is_default, created_at FROM zeus_models ORDER BY display_name",
            )
            .fetch_all(db)
            .await
        }
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let caps: Vec<String> = serde_json::from_str(&r.4).unwrap_or_default();
                ZeusModelRow {
                    id: r.0,
                    provider_id: r.1,
                    model_name: r.2,
                    display_name: r.3,
                    capabilities: caps,
                    enabled: r.5 != 0,
                    is_default: r.6 != 0,
                    created_at: r.7,
                }
            })
            .collect())
    }

    pub async fn resolve_model_for_agent(
        db: &DbPool,
        _agent_id: &str,
        preferred_capabilities: &[&str],
    ) -> Result<Option<(String, String, String)>> {
        // Returns (provider_id, model_id, model_name)
        let models = Self::list_models(db, None).await?;
        let enabled: Vec<_> = models.into_iter().filter(|m| m.enabled).collect();
        if enabled.is_empty() {
            return Ok(None);
        }

        for cap in preferred_capabilities {
            if let Some(m) = enabled
                .iter()
                .find(|m| m.capabilities.iter().any(|c| c == cap))
            {
                return Ok(Some((
                    m.provider_id.clone(),
                    m.id.clone(),
                    m.model_name.clone(),
                )));
            }
        }

        if let Some(m) = enabled.iter().find(|m| m.is_default) {
            return Ok(Some((
                m.provider_id.clone(),
                m.id.clone(),
                m.model_name.clone(),
            )));
        }

        let first = &enabled[0];
        Ok(Some((
            first.provider_id.clone(),
            first.id.clone(),
            first.model_name.clone(),
        )))
    }
}
