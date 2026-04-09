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
use crate::services::{
    AuthService, ConsoleService, EventService, MetricsService, MigrationService, NetworkService,
    PluginService, StorageService, TopologyService, VmService,
};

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
    pub config: Arc<Config>,
    pub login_rate_limiter: routes::auth::LoginRateLimiter,
}
