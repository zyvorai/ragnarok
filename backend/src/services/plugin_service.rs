use crate::error::AppError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginStatus {
    Enabled,
    Disabled,
    Error,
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
    plugins: Arc<RwLock<HashMap<String, Plugin>>>,
}

impl PluginService {
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn init_builtin_plugins(&self) {
        let builtins = vec![
            Plugin {
                id: "kubevirt-snapshots".to_string(),
                name: "KubeVirt Snapshots".to_string(),
                description: "Native KubeVirt VirtualMachineSnapshot backup and restore"
                    .to_string(),
                version: "1.0.0".to_string(),
                plugin_type: PluginType::BackupProvider,
                status: PluginStatus::Enabled,
                config: serde_json::json!({"provider": "kubevirt-native"}),
                capabilities: vec!["snapshot".to_string(), "restore".to_string()],
                author: Some("KubeVM Studio".to_string()),
                homepage: None,
                registered_at: Utc::now(),
            },
            Plugin {
                id: "prometheus-metrics".to_string(),
                name: "Prometheus Metrics".to_string(),
                description: "Prometheus-based monitoring and alerting integration".to_string(),
                version: "1.0.0".to_string(),
                plugin_type: PluginType::MonitoringExporter,
                status: PluginStatus::Enabled,
                config: serde_json::json!({"provider": "prometheus"}),
                capabilities: vec![
                    "metrics".to_string(),
                    "alerts".to_string(),
                    "dashboards".to_string(),
                ],
                author: Some("KubeVM Studio".to_string()),
                homepage: None,
                registered_at: Utc::now(),
            },
            Plugin {
                id: "multus-networking".to_string(),
                name: "Multus CNI".to_string(),
                description:
                    "Multi-network support via Multus CNI and NetworkAttachmentDefinitions"
                        .to_string(),
                version: "1.0.0".to_string(),
                plugin_type: PluginType::NetworkProvider,
                status: PluginStatus::Enabled,
                config: serde_json::json!({"provider": "multus"}),
                capabilities: vec![
                    "multi-network".to_string(),
                    "sr-iov".to_string(),
                    "bridge".to_string(),
                ],
                author: Some("KubeVM Studio".to_string()),
                homepage: None,
                registered_at: Utc::now(),
            },
        ];

        let mut plugins = self.plugins.write().await;
        for p in builtins {
            plugins.insert(p.id.clone(), p);
        }
    }

    pub async fn list_plugins(&self) -> PluginListResponse {
        let plugins = self.plugins.read().await;
        let list: Vec<Plugin> = plugins.values().cloned().collect();
        let total = list.len();
        PluginListResponse {
            plugins: list,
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
        let plugins = self.plugins.read().await;
        plugins
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("Plugin '{}' not found", id)))
    }

    pub async fn register_plugin(&self, reg: PluginRegistration) -> Result<Plugin, AppError> {
        let id = reg.name.to_lowercase().replace(' ', "-");

        // Check for duplicate
        {
            let plugins = self.plugins.read().await;
            if plugins.contains_key(&id) {
                return Err(AppError::Conflict(format!(
                    "Plugin '{}' already registered",
                    id
                )));
            }
        }

        let plugin = Plugin {
            id: id.clone(),
            name: reg.name,
            description: reg.description,
            version: reg.version,
            plugin_type: reg.plugin_type,
            status: PluginStatus::Enabled,
            config: reg.config.unwrap_or(serde_json::json!({})),
            capabilities: reg.capabilities.unwrap_or_default(),
            author: reg.author,
            homepage: reg.homepage,
            registered_at: Utc::now(),
        };

        let mut plugins = self.plugins.write().await;
        plugins.insert(id, plugin.clone());
        Ok(plugin)
    }

    pub async fn unregister_plugin(&self, id: &str) -> Result<(), AppError> {
        let mut plugins = self.plugins.write().await;
        if plugins.remove(id).is_none() {
            return Err(AppError::NotFound(format!("Plugin '{}' not found", id)));
        }
        Ok(())
    }

    pub async fn toggle_plugin(&self, id: &str, enabled: bool) -> Result<Plugin, AppError> {
        let mut plugins = self.plugins.write().await;
        let plugin = plugins.get_mut(id).ok_or_else(|| {
            AppError::NotFound(format!("Plugin '{}' not found", id))
        })?;
        plugin.status = if enabled {
            PluginStatus::Enabled
        } else {
            PluginStatus::Disabled
        };
        Ok(plugin.clone())
    }
}
