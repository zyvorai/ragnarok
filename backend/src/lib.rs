pub mod ai;
pub mod config;
pub mod error;
pub mod kube;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod services;

use std::sync::Arc;

use crate::config::Config;
use crate::middleware::rate_limit::GlobalRateLimiter;
use crate::services::{
    AuditService, AuthService, ConsoleService, EventService, MetricsService, MigrationService,
    NetworkService, PluginService, StorageService, TemplateService, TopologyService, VmService,
};
use serde::Serialize;
use sqlx::SqlitePool;
use tokio::sync::broadcast;

/// Server-Sent Event payload pushed to connected clients.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type")]
pub enum SseEvent {
    VmStateChanged {
        vm_name: String,
        namespace: String,
        new_status: String,
    },
    MigrationProgress {
        migration_name: String,
        progress_percent: f64,
    },
    IncidentDetected {
        incident_id: String,
        title: String,
        severity: String,
    },
    AuditAction {
        action: String,
        resource: String,
        username: String,
    },
}

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub vm_service: Arc<VmService>,
    pub network_service: Arc<NetworkService>,
    pub storage_service: Arc<StorageService>,
    pub metrics_service: Arc<MetricsService>,
    pub auth_service: Arc<AuthService>,
    pub console_service: Arc<ConsoleService>,
    pub event_service: Arc<EventService>,
    pub migration_service: Arc<MigrationService>,
    pub topology_service: Arc<TopologyService>,
    pub plugin_service: Arc<PluginService>,
    pub ai_state: routes::ai::AiState,
    pub audit_service: Arc<AuditService>,
    pub template_service: Arc<TemplateService>,
    pub config: Arc<Config>,
    pub login_rate_limiter: routes::auth::LoginRateLimiter,
    pub global_rate_limiter: GlobalRateLimiter,
    pub db: SqlitePool,
    pub event_tx: broadcast::Sender<SseEvent>,
}
