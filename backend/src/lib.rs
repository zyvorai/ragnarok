// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod ai;
pub mod confidential;
pub mod config;
pub mod db;
pub mod ecosystem;
pub mod error;
pub mod fluxvm;
pub mod grpc;
pub mod intelligence;
pub mod kube;
pub mod licensing;
pub mod middleware;
pub mod models;
pub mod namespace_scope;
pub mod routes;
pub mod services;
pub mod zeus;

use std::sync::Arc;

use crate::config::Config;
use crate::db::DbPool;
use crate::middleware::rate_limit::GlobalRateLimiter;
use crate::services::{
    cluster_manager::ClusterManager, AuditService, AuthService, ConsoleService, EventService,
    ExposureService, MetricsService, MigrationService, NetworkService, PluginService,
    SecurityGroupService, StorageService, TemplateService, TopologyService, VmService,
};
use serde::Serialize;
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
    pub security_group_service: Arc<SecurityGroupService>,
    pub exposure_service: Arc<ExposureService>,
    pub cluster_manager: Arc<ClusterManager>,
    pub config: Arc<Config>,
    pub login_rate_limiter: routes::auth::LoginRateLimiter,
    pub global_rate_limiter: GlobalRateLimiter,
    pub db: DbPool,
    pub event_tx: broadcast::Sender<SseEvent>,
}
