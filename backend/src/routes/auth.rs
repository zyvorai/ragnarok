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

use crate::error::AppError;
use crate::models::{LoginRequest, LoginResponse, RefreshTokenRequest};
use crate::AppState;

// Re-export for use in main.rs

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
        tracing::debug!("LoginRateLimiter initialized: max_attempts={} window={}s", max_attempts, window_secs);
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

        let entry = attempts.entry(key.to_string()).or_default();
        // Remove expired entries
        let before = entry.len();
        entry.retain(|t| now.duration_since(*t) < window);
        if before != entry.len() {
            tracing::debug!("Rate limiter: expired {} entries for {}", before - entry.len(), key);
        }

        if entry.len() >= self.max_attempts {
            tracing::warn!("Rate limit exceeded for login from: {}", key);
            return Err(AppError::ValidationError(
                "Too many login attempts. Please try again later.".to_string(),
            ));
        }

        entry.push(now);
        Ok(())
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
    let client_ip = addr.ip().to_string();

    // Rate limit check
    state.login_rate_limiter.check_rate_limit(&client_ip).await?;

    tracing::info!("Login attempt for user: {}", payload.username);
    tracing::debug!("Login from IP: {}", client_ip);

    // Authenticate user and generate tokens
    let login_response = state
        .auth_service
        .authenticate(&payload.username, &payload.password)
        .await?;

    tracing::info!("User {} logged in successfully", payload.username);
    tracing::debug!("Issued token for user={} role={:?}", login_response.user.username, login_response.user.role);

    Ok(Json(login_response))
}

/// Token refresh endpoint
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::debug!("Token refresh requested");

    // Refresh the access token
    let new_token = state.auth_service.refresh(&payload.refresh_token).await?;
    tracing::info!("Token refreshed successfully");

    Ok(Json(json!({
        "token": new_token,
    })))
}
