// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod app;
pub mod config;
pub mod db;
pub mod error;
pub mod kata;
pub mod kube;
pub mod licensing;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod services;

use std::sync::Arc;

use crate::config::Config;
use crate::db::DbPool;
use crate::middleware::rate_limit::GlobalRateLimiter;
use crate::services::{AuditService, AuthService};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub auth_service: Arc<AuthService>,
    pub audit_service: Arc<AuditService>,
    pub kube: crate::kube::KubeHandle,
    pub config: Arc<Config>,
    pub login_rate_limiter: routes::auth::LoginRateLimiter,
    pub global_rate_limiter: GlobalRateLimiter,
    pub db: DbPool,
}

impl AppState {
    pub fn new(config: Config, db: DbPool) -> Self {
        let auth_service =
            AuthService::new(config.jwt_secret.clone(), config.token_expiry, db.clone());
        Self {
            auth_service: Arc::new(auth_service),
            audit_service: Arc::new(AuditService::new(db.clone())),
            kube: crate::kube::KubeHandle::default(),
            login_rate_limiter: routes::auth::LoginRateLimiter::default(),
            global_rate_limiter: GlobalRateLimiter::new(config.rate_limit_per_minute, 60),
            config: Arc::new(config),
            db,
        }
    }
}
