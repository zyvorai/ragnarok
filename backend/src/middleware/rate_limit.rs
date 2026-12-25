// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{ConnectInfo, Request, State},
    middleware::Next,
    response::Response,
};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

use crate::AppState;
use crate::error::AppError;
use crate::middleware::client_ip::trusted_client_ip;

const MAX_TRACKED_IPS: usize = 50_000;

/// Sliding-window rate limiter keyed by client IP address.
#[derive(Clone)]
pub struct GlobalRateLimiter {
    requests: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    max_requests: usize,
    window_secs: u64,
}

impl GlobalRateLimiter {
    pub fn new(max_requests: usize, window_secs: u64) -> Self {
        Self {
            requests: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window_secs,
        }
    }

    pub async fn check(&self, key: &str) -> Result<(), AppError> {
        let mut map = self.requests.lock().await;
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        // Periodic cleanup when at half capacity
        if map.len() >= MAX_TRACKED_IPS / 2 {
            map.retain(|_, entries| {
                entries.retain(|t| now.duration_since(*t) < window);
                !entries.is_empty()
            });
            if map.len() >= MAX_TRACKED_IPS {
                return Err(AppError::TooManyRequests(
                    "Server under high load. Please try again later.".to_string(),
                ));
            }
        }

        let entry = map.entry(key.to_string()).or_default();
        entry.retain(|t| now.duration_since(*t) < window);

        if entry.len() >= self.max_requests {
            return Err(AppError::TooManyRequests(
                "Rate limit exceeded. Please slow down.".to_string(),
            ));
        }

        entry.push(now);
        Ok(())
    }
}

/// Global rate-limit middleware. Applied per-IP using a sliding window.
pub async fn global_rate_limit(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let client_ip = trusted_client_ip(addr.ip(), &state.config.trusted_proxies, req.headers());
    state
        .global_rate_limiter
        .check(&client_ip.to_string())
        .await?;
    Ok(next.run(req).await)
}
