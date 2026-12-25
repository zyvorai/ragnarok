// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::config::Config;
use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::models::Role;

const LDAP_SETTINGS_KEY: &str = "ldap";
const SECURITY_SETTINGS_KEY: &str = "security";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecuritySettings {
    #[serde(default)]
    pub require_mfa: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SecuritySettingsResponse {
    pub require_mfa: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSecuritySettingsRequest {
    pub require_mfa: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LdapSettings {
    pub enabled: bool,
    pub url: Option<String>,
    pub base_dn: Option<String>,
    pub user_filter: String,
    pub default_role: String,
    pub bind_dn: Option<String>,
    /// Stored in DB; never returned on GET.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bind_password: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LdapSettingsResponse {
    pub enabled: bool,
    pub url: Option<String>,
    pub base_dn: Option<String>,
    pub user_filter: String,
    pub default_role: String,
    pub bind_dn: Option<String>,
    pub bind_password_configured: bool,
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLdapSettingsRequest {
    pub enabled: Option<bool>,
    pub url: Option<String>,
    pub base_dn: Option<String>,
    pub user_filter: Option<String>,
    pub default_role: Option<String>,
    pub bind_dn: Option<String>,
    pub bind_password: Option<String>,
}

#[derive(FromRow)]
struct SettingRow {
    value: String,
}

pub struct SettingsService;

impl SettingsService {
    pub async fn get_ldap_settings(db: &DbPool, config: &Config) -> Result<LdapSettingsResponse> {
        let stored = Self::load_ldap_from_db(db).await?;
        let effective = Self::merge_ldap(config, stored.as_ref());

        Ok(LdapSettingsResponse {
            enabled: effective.enabled,
            url: effective.url.clone(),
            base_dn: effective.base_dn.clone(),
            user_filter: effective.user_filter.clone(),
            default_role: effective.default_role.clone(),
            bind_dn: effective.bind_dn.clone(),
            bind_password_configured: effective
                .bind_password
                .as_ref()
                .map(|s| !s.is_empty())
                .unwrap_or(false)
                || config.ldap_url.is_some(),
            source: if stored.is_some() {
                "database".to_string()
            } else {
                "environment".to_string()
            },
        })
    }

    pub async fn update_ldap_settings(
        db: &DbPool,
        config: &Config,
        req: UpdateLdapSettingsRequest,
    ) -> Result<LdapSettingsResponse> {
        let mut current = Self::merge_ldap(config, Self::load_ldap_from_db(db).await?.as_ref());

        if let Some(v) = req.enabled {
            current.enabled = v;
        }
        if let Some(v) = req.url {
            current.url = Some(v);
        }
        if let Some(v) = req.base_dn {
            current.base_dn = Some(v);
        }
        if let Some(v) = req.user_filter {
            current.user_filter = v;
        }
        if let Some(v) = req.default_role {
            current.default_role = v;
        }
        if let Some(v) = req.bind_dn {
            current.bind_dn = Some(v);
        }
        if let Some(v) = req.bind_password {
            if v.is_empty() {
                current.bind_password = None;
            } else {
                current.bind_password = Some(v);
            }
        }

        let now = chrono::Utc::now().to_rfc3339();
        let json = serde_json::to_string(&current)
            .map_err(|e| AppError::Internal(format!("LDAP settings serialize: {}", e)))?;

        sqlx::query(
            "INSERT INTO system_settings (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(LDAP_SETTINGS_KEY)
        .bind(&json)
        .bind(&now)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save LDAP settings: {}", e)))?;

        Self::get_ldap_settings(db, config).await
    }

    pub async fn effective_ldap_config(db: &DbPool, config: &Config) -> LdapEffectiveConfig {
        let stored = Self::load_ldap_from_db(db).await.ok().flatten();
        let merged = Self::merge_ldap(config, stored.as_ref());
        LdapEffectiveConfig {
            enabled: merged.enabled || config.ldap_enabled,
            url: merged.url.or_else(|| config.ldap_url.clone()),
            base_dn: merged.base_dn.or_else(|| config.ldap_base_dn.clone()),
            user_filter: if merged.user_filter.is_empty() {
                config.ldap_user_filter.clone()
            } else {
                merged.user_filter
            },
            default_role: parse_role(&merged.default_role)
                .unwrap_or(config.ldap_default_role.clone()),
            bind_dn: merged.bind_dn,
            bind_password: merged.bind_password,
        }
    }

    async fn load_ldap_from_db(db: &DbPool) -> Result<Option<LdapSettings>> {
        let row =
            sqlx::query_as::<_, SettingRow>("SELECT value FROM system_settings WHERE key = $1")
                .bind(LDAP_SETTINGS_KEY)
                .fetch_optional(db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to load LDAP settings: {}", e)))?;

        Ok(row.and_then(|r| serde_json::from_str(&r.value).ok()))
    }

    fn merge_ldap(config: &Config, stored: Option<&LdapSettings>) -> LdapSettings {
        let mut out = stored.cloned().unwrap_or_default();
        if !config.ldap_enabled && !out.enabled {
            out.enabled = config.ldap_enabled;
        }
        if out.url.is_none() {
            out.url = config.ldap_url.clone();
        }
        if out.base_dn.is_none() {
            out.base_dn = config.ldap_base_dn.clone();
        }
        if out.user_filter.is_empty() {
            out.user_filter = config.ldap_user_filter.clone();
        }
        if out.default_role.is_empty() {
            out.default_role = format!("{:?}", config.ldap_default_role).to_lowercase();
        }
        out
    }

    pub async fn get_security_settings(db: &DbPool) -> Result<SecuritySettingsResponse> {
        let stored = Self::load_security_from_db(db).await?;
        Ok(SecuritySettingsResponse {
            require_mfa: stored.require_mfa,
        })
    }

    pub async fn update_security_settings(
        db: &DbPool,
        req: UpdateSecuritySettingsRequest,
    ) -> Result<SecuritySettingsResponse> {
        let mut current = Self::load_security_from_db(db).await?;
        if let Some(v) = req.require_mfa {
            current.require_mfa = v;
        }
        let now = chrono::Utc::now().to_rfc3339();
        let json = serde_json::to_string(&current)
            .map_err(|e| AppError::Internal(format!("Security settings serialize: {}", e)))?;
        sqlx::query(
            "INSERT INTO system_settings (key, value, updated_at) VALUES ($1, $2, $3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(SECURITY_SETTINGS_KEY)
        .bind(&json)
        .bind(&now)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save security settings: {}", e)))?;
        Self::get_security_settings(db).await
    }

    pub async fn require_mfa_enabled(db: &DbPool) -> Result<bool> {
        Ok(Self::load_security_from_db(db).await?.require_mfa)
    }

    async fn load_security_from_db(db: &DbPool) -> Result<SecuritySettings> {
        let row =
            sqlx::query_as::<_, SettingRow>("SELECT value FROM system_settings WHERE key = $1")
                .bind(SECURITY_SETTINGS_KEY)
                .fetch_optional(db)
                .await
                .map_err(|e| {
                    AppError::Internal(format!("Failed to load security settings: {}", e))
                })?;
        Ok(row
            .and_then(|r| serde_json::from_str(&r.value).ok())
            .unwrap_or_default())
    }

    /// Test LDAP connectivity (bind + search) without issuing a login token.
    pub async fn test_ldap(db: &DbPool, config: &Config) -> Result<String> {
        let effective = Self::effective_ldap_config(db, config).await;
        if !effective.enabled {
            return Err(AppError::ValidationError("LDAP is not enabled".into()));
        }
        let url = effective
            .url
            .clone()
            .ok_or_else(|| AppError::ValidationError("LDAP URL required".into()))?;
        let base_dn = effective
            .base_dn
            .clone()
            .ok_or_else(|| AppError::ValidationError("LDAP base DN required".into()))?;
        let bind_dn = effective.bind_dn.clone();
        let bind_password = effective.bind_password.clone();

        let result = tokio::task::spawn_blocking(move || {
            use ldap3::{LdapConn, Scope};
            let mut ldap = LdapConn::new(&url).map_err(|e| format!("connect: {}", e))?;
            if let (Some(bind_dn), Some(pass)) = (bind_dn.as_ref(), bind_password.as_ref()) {
                ldap.simple_bind(bind_dn, pass)
                    .map_err(|e| format!("service bind: {}", e))?
                    .success()
                    .map_err(|e| format!("service bind failed: {}", e))?;
            }
            ldap.search(&base_dn, Scope::Base, "(objectClass=*)", vec!["dn"])
                .map_err(|e| format!("search: {}", e))?
                .success()
                .map_err(|e| format!("search failed: {}", e))?;
            Ok::<_, String>("LDAP connection and base DN lookup succeeded".to_string())
        })
        .await
        .map_err(|e| AppError::Internal(format!("LDAP test task: {}", e)))?;

        result.map_err(AppError::ValidationError)
    }
}

#[derive(Debug, Clone)]
pub struct LdapEffectiveConfig {
    pub enabled: bool,
    pub url: Option<String>,
    pub base_dn: Option<String>,
    pub user_filter: String,
    pub default_role: Role,
    pub bind_dn: Option<String>,
    pub bind_password: Option<String>,
}

fn parse_role(s: &str) -> Option<Role> {
    match s.to_lowercase().as_str() {
        "admin" => Some(Role::Admin),
        "developer" => Some(Role::Developer),
        "viewer" => Some(Role::Viewer),
        _ => None,
    }
}
