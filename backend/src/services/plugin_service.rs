// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use crate::error::AppError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub plugin_type: PluginType,
    pub status: PluginStatus,
    pub config: serde_json::Value,
    pub capabilities: Vec<String>,
    pub author: Option<String>,
    pub homepage: Option<String>,
    pub registered_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginType {
    BackupProvider,
    CloudSync,
    MigrationTool,
    MonitoringExporter,
    NetworkProvider,
    StorageProvider,
    Custom,
}

impl std::fmt::Display for PluginType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BackupProvider => write!(f, "backup_provider"),
            Self::CloudSync => write!(f, "cloud_sync"),
            Self::MigrationTool => write!(f, "migration_tool"),
            Self::MonitoringExporter => write!(f, "monitoring_exporter"),
            Self::NetworkProvider => write!(f, "network_provider"),
            Self::StorageProvider => write!(f, "storage_provider"),
            Self::Custom => write!(f, "custom"),
        }
    }
}

impl PluginType {
    fn from_str(s: &str) -> Self {
        match s {
            "backup_provider" => Self::BackupProvider,
            "cloud_sync" => Self::CloudSync,
            "migration_tool" => Self::MigrationTool,
            "monitoring_exporter" => Self::MonitoringExporter,
            "network_provider" => Self::NetworkProvider,
            "storage_provider" => Self::StorageProvider,
            _ => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginStatus {
    Enabled,
    Disabled,
    Error,
}

impl std::fmt::Display for PluginStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Enabled => write!(f, "enabled"),
            Self::Disabled => write!(f, "disabled"),
            Self::Error => write!(f, "error"),
        }
    }
}

impl PluginStatus {
    fn from_str(s: &str) -> Self {
        match s {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            "error" => Self::Error,
            _ => Self::Disabled,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginRegistration {
    pub name: String,
    pub description: String,
    pub version: String,
    pub plugin_type: PluginType,
    pub config: Option<serde_json::Value>,
    pub capabilities: Option<Vec<String>>,
    pub author: Option<String>,
    pub homepage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginListResponse {
    pub plugins: Vec<Plugin>,
    pub total: usize,
    pub available_types: Vec<String>,
}

pub struct PluginService {
    db: DbPool,
}

impl PluginService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    pub async fn init_builtin_plugins(&self) {
        let builtins = vec![
            (
                "kubevirt-snapshots",
                "KubeVirt Snapshots",
                "Native KubeVirt VirtualMachineSnapshot backup and restore",
                "1.0.0",
                "backup_provider",
                r#"{"provider":"kubevirt-native"}"#,
                r#"["snapshot","restore"]"#,
            ),
            (
                "prometheus-metrics",
                "Prometheus Metrics",
                "Prometheus-based monitoring and alerting integration",
                "1.0.0",
                "monitoring_exporter",
                r#"{"provider":"prometheus"}"#,
                r#"["metrics","alerts","dashboards"]"#,
            ),
            (
                "multus-networking",
                "Multus CNI",
                "Multi-network support via Multus CNI and NetworkAttachmentDefinitions",
                "1.0.0",
                "network_provider",
                r#"{"provider":"multus"}"#,
                r#"["multi-network","sr-iov","bridge"]"#,
            ),
        ];

        for (id, name, desc, version, ptype, config, caps) in builtins {
            let now = Utc::now().to_rfc3339();
            if let Err(e) = sqlx::query(
                "INSERT OR IGNORE INTO plugins (id, name, description, version, plugin_type, status, config, capabilities, author, registered_at)
                 VALUES (?, ?, ?, ?, ?, 'enabled', ?, ?, 'Ragnarok', ?)"
            )
            .bind(id)
            .bind(name)
            .bind(desc)
            .bind(version)
            .bind(ptype)
            .bind(config)
            .bind(caps)
            .bind(&now)
            .execute(&self.db)
            .await
            {
                tracing::error!("Failed to seed builtin plugin '{}': {}", id, e);
            }
        }
    }

    pub async fn list_plugins(&self) -> PluginListResponse {
        let rows = sqlx::query_as::<_, PluginRow>(
            "SELECT id, name, description, version, plugin_type, status, config, capabilities, author, homepage, registered_at FROM plugins"
        )
        .fetch_all(&self.db)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Failed to list plugins from database: {}", e);
            Vec::new()
        });

        let plugins: Vec<Plugin> = rows.into_iter().map(|r| r.into()).collect();
        let total = plugins.len();

        PluginListResponse {
            plugins,
            total,
            available_types: vec![
                "backup_provider".to_string(),
                "cloud_sync".to_string(),
                "migration_tool".to_string(),
                "monitoring_exporter".to_string(),
                "network_provider".to_string(),
                "storage_provider".to_string(),
                "custom".to_string(),
            ],
        }
    }

    pub async fn get_plugin(&self, id: &str) -> Result<Plugin, AppError> {
        let row = sqlx::query_as::<_, PluginRow>(
            "SELECT id, name, description, version, plugin_type, status, config, capabilities, author, homepage, registered_at FROM plugins WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        match row {
            Some(r) => Ok(r.into()),
            None => Err(AppError::NotFound(format!("Plugin '{}' not found", id))),
        }
    }

    pub async fn register_plugin(&self, reg: PluginRegistration) -> Result<Plugin, AppError> {
        let id = reg.name.to_lowercase().replace(' ', "-");
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let plugin_type_str = reg.plugin_type.to_string();
        let config_val = reg.config.unwrap_or(serde_json::json!({}));
        let caps_val = reg.capabilities.unwrap_or_default();
        let config_str = serde_json::to_string(&config_val).unwrap_or_else(|_| "{}".to_string());
        let caps_str = serde_json::to_string(&caps_val).unwrap_or_else(|_| "[]".to_string());

        let result = sqlx::query(
            "INSERT INTO plugins (id, name, description, version, plugin_type, status, config, capabilities, author, homepage, registered_at)
             VALUES (?, ?, ?, ?, ?, 'enabled', ?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(&reg.name)
        .bind(&reg.description)
        .bind(&reg.version)
        .bind(&plugin_type_str)
        .bind(&config_str)
        .bind(&caps_str)
        .bind(&reg.author)
        .bind(&reg.homepage)
        .bind(&now_str)
        .execute(&self.db)
        .await;

        match result {
            Ok(_) => Ok(Plugin {
                id,
                name: reg.name,
                description: reg.description,
                version: reg.version,
                plugin_type: reg.plugin_type,
                status: PluginStatus::Enabled,
                config: config_val,
                capabilities: caps_val,
                author: reg.author,
                homepage: reg.homepage,
                registered_at: now,
            }),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("UNIQUE") {
                    Err(AppError::Conflict(format!(
                        "Plugin '{}' already registered",
                        id
                    )))
                } else {
                    Err(AppError::Internal(format!(
                        "Failed to register plugin: {}",
                        e
                    )))
                }
            }
        }
    }

    pub async fn unregister_plugin(&self, id: &str) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM plugins WHERE id = ?")
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Plugin '{}' not found", id)));
        }
        Ok(())
    }

    pub async fn toggle_plugin(&self, id: &str, enabled: bool) -> Result<Plugin, AppError> {
        let status = if enabled { "enabled" } else { "disabled" };
        let result = sqlx::query("UPDATE plugins SET status = ? WHERE id = ?")
            .bind(status)
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Plugin '{}' not found", id)));
        }

        self.get_plugin(id).await
    }
}

#[derive(sqlx::FromRow)]
struct PluginRow {
    id: String,
    name: String,
    description: String,
    version: String,
    plugin_type: String,
    status: String,
    config: String,
    capabilities: String,
    author: Option<String>,
    homepage: Option<String>,
    registered_at: String,
}

impl From<PluginRow> for Plugin {
    fn from(r: PluginRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            version: r.version,
            plugin_type: PluginType::from_str(&r.plugin_type),
            status: PluginStatus::from_str(&r.status),
            config: serde_json::from_str(&r.config).unwrap_or(serde_json::json!({})),
            capabilities: serde_json::from_str(&r.capabilities).unwrap_or_default(),
            author: r.author,
            homepage: r.homepage,
            registered_at: chrono::DateTime::parse_from_rfc3339(&r.registered_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}
