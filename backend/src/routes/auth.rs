use axum::{
    extract::{ConnectInfo, State},
    response::Json,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

use axum::Extension;

use crate::error::AppError;
use crate::middleware::permissions::permissions_for_role;
use crate::models::{LoginRequest, LoginResponse, RefreshTokenRequest};
use crate::services::auth_service::Claims;
use crate::AppState;

/// Maximum number of distinct IPs tracked to prevent memory exhaustion.
const MAX_TRACKED_IPS: usize = 10_000;

/// Simple in-memory rate limiter for login attempts.
/// Tracks attempts per IP and rejects if threshold is exceeded.
#[derive(Clone)]
pub struct LoginRateLimiter {
    attempts: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    max_attempts: usize,
    window_secs: u64,
}

impl LoginRateLimiter {
    pub fn new(max_attempts: usize, window_secs: u64) -> Self {
        Self {
            attempts: Arc::new(Mutex::new(HashMap::new())),
            max_attempts,
            window_secs,
        }
    }

    async fn check_rate_limit(&self, key: &str) -> Result<(), AppError> {
        let mut attempts = self.attempts.lock().await;
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        // Cleanup expired entries when map approaches capacity to prevent memory exhaustion
        if attempts.len() >= MAX_TRACKED_IPS / 2 {
            attempts.retain(|_, entries| {
                entries.retain(|t| now.duration_since(*t) < window);
                !entries.is_empty()
            });
            // If still over limit after cleanup, reject to prevent memory exhaustion
            if attempts.len() >= MAX_TRACKED_IPS {
                tracing::warn!("Rate limiter tracking {} IPs, at capacity", attempts.len());
                return Err(AppError::TooManyRequests(
                    "Server under high load. Please try again later.".to_string(),
                ));
            }
        }

        let entry = attempts.entry(key.to_string()).or_default();
        // Remove expired entries for this key
        entry.retain(|t| now.duration_since(*t) < window);
        if entry.len() >= self.max_attempts {
            tracing::warn!("Rate limit exceeded for login from: {}", key);
            return Err(AppError::TooManyRequests(
                "Too many login attempts. Please try again later.".to_string(),
            ));
        }

        entry.push(now);
        Ok(())
    }

    /// Remove rate limit entries for an IP on successful authentication
    pub async fn record_success(&self, key: &str) {
        let mut attempts = self.attempts.lock().await;
        attempts.remove(key);
    }
}

impl Default for LoginRateLimiter {
    fn default() -> Self {
        // 10 attempts per 60 seconds per IP
        Self::new(10, 60)
    }
}

/// User login endpoint
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    // Validate input lengths to prevent abuse
    if payload.username.is_empty() || payload.username.len() > 256 {
        return Err(AppError::ValidationError(
            "Username must be between 1 and 256 characters".to_string(),
        ));
    }
    if payload.password.is_empty() || payload.password.len() > 1024 {
        return Err(AppError::ValidationError(
            "Password must be between 1 and 1024 characters".to_string(),
        ));
    }

    let client_ip = addr.ip().to_string();

    // Rate limit check
    state
        .login_rate_limiter
        .check_rate_limit(&client_ip)
        .await?;

    tracing::info!("Login attempt for user: {}", payload.username);

    let ldap_effective =
        crate::services::settings_service::SettingsService::effective_ldap_config(
            &state.db,
            &state.config,
        )
        .await;

    let login_response = if ldap_effective.enabled {
        let user = payload.username.clone();
        let pass = payload.password.clone();
        let ldap_result = tokio::task::spawn_blocking(move || {
            crate::services::ldap_auth::try_ldap(&ldap_effective, &user, &pass)
        })
        .await
        .map_err(|e| AppError::Internal(format!("LDAP task failed: {}", e)))?;

        if let Some(ldap_user) = ldap_result {
            state
                .auth_service
                .issue_login(&ldap_user.username, ldap_user.email, ldap_user.role)
                .await?
        } else {
            state
                .auth_service
                .authenticate(&payload.username, &payload.password)
                .await?
        }
    } else {
        state
            .auth_service
            .authenticate(&payload.username, &payload.password)
            .await?
    };

    tracing::info!("User {} logged in successfully", payload.username);

    // Clear rate limit on success so legitimate users aren't penalized
    state
        .login_rate_limiter
        .record_success(&client_ip)
        .await;

    Ok(Json(login_response))
}

/// Token refresh endpoint
pub async fn refresh_token(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<Value>, AppError> {
    // Rate limit refresh attempts (reuse login rate limiter)
    let client_ip = addr.ip().to_string();
    state
        .login_rate_limiter
        .check_rate_limit(&format!("refresh:{}", client_ip))
        .await?;

    // Refresh the access token
    let new_token = state.auth_service.refresh(&payload.refresh_token).await?;
    tracing::info!("Token refreshed successfully");

    Ok(Json(json!({
        "token": new_token,
    })))
}

/// Public endpoint returning auth configuration (OIDC availability)
pub async fn auth_config(
    State(state): State<AppState>,
) -> Json<Value> {
    let oidc_enabled = state.config.oidc_issuer.is_some() && state.config.oidc_client_id.is_some();
    let oidc_authorize_url = if oidc_enabled {
        let issuer = state.config.oidc_issuer.as_deref().unwrap_or("");
        let client_id = state.config.oidc_client_id.as_deref().unwrap_or("");
        let redirect_uri = state.config.oidc_redirect_uri.as_deref().unwrap_or("");

        fn url_encode(s: &str) -> String {
            s.bytes()
                .map(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        String::from(b as char)
                    }
                    _ => format!("%{:02X}", b),
                })
                .collect()
        }

        let base = state
            .config
            .oidc_authorization_endpoint
            .clone()
            .unwrap_or_else(|| format!("{}/authorize", issuer.trim_end_matches('/')));

        Some(format!(
            "{}?client_id={}&redirect_uri={}&response_type=code&scope=openid+profile+email",
            base,
            url_encode(client_id),
            url_encode(redirect_uri)
        ))
    } else {
        None
    };

    Json(json!({
        "oidc_enabled": oidc_enabled,
        "oidc_authorize_url": oidc_authorize_url,
        "ldap_enabled": state.config.ldap_enabled,
        "openai_configured": state.config.openai_api_key.is_some(),
        "prometheus_url": state.config.prometheus_url,
        "grafana_url": state.config.grafana_url,
    }))
}

fn permission_ids(role: &str) -> Vec<&'static str> {
    use crate::middleware::permissions::Permission;
    permissions_for_role(role)
        .iter()
        .map(|p| match p {
            Permission::VmRead => "vm_read",
            Permission::VmWrite => "vm_write",
            Permission::VmDelete => "vm_delete",
            Permission::VmMigrate => "vm_migrate",
            Permission::StorageWrite => "storage_write",
            Permission::NetworkWrite => "network_write",
            Permission::GitopsRead => "gitops_read",
            Permission::GitopsWrite => "gitops_write",
            Permission::GitopsReconcile => "gitops_reconcile",
            Permission::BackupRead => "backup_read",
            Permission::BackupWrite => "backup_write",
            Permission::ClusterManage => "cluster_manage",
            Permission::UserManage => "user_manage",
            Permission::QuotaManage => "quota_manage",
            Permission::SettingsAdmin => "settings_admin",
            Permission::PluginManage => "plugin_manage",
            Permission::AiRun => "ai_run",
            Permission::AuditRead => "audit_read",
        })
        .collect()
}

/// Return fine-grained permissions for the authenticated user's role.
pub async fn my_permissions(Extension(claims): Extension<Claims>) -> Json<Value> {
    Json(json!({
        "role": claims.role,
        "permissions": permission_ids(&claims.role),
    }))
}
