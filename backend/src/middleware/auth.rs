// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::AppState;
use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};

/// Extract bearer token from Authorization header or `token` query parameter.
/// Query parameter fallback is needed for WebSocket connections where browsers
/// cannot set custom headers on the upgrade request.
fn extract_token(req: &Request) -> Option<String> {
    // Try Authorization header first
    if let Some(header) = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
    {
        if let Some(token) = header.strip_prefix("Bearer ") {
            return Some(token.to_string());
        }
    }
    // Fallback: query parameter (for WebSocket upgrade requests).
    // Parse properly to handle URL-encoded token values.
    req.uri()
        .query()
        .and_then(|q| {
            q.split('&')
                .find_map(|pair| {
                    let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                    if key == "token" {
                        // Decode percent-encoded characters (e.g., %2B -> +)
                        Some(percent_decode(value))
                    } else {
                        None
                    }
                })
        })
}

/// Decode percent-encoded query parameter values.
/// Invalid or truncated percent sequences (e.g., `%`, `%2`, `%ZZ`) are preserved as-is.
fn percent_decode(input: &str) -> String {
    let mut result = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 < bytes.len() {
                if let Ok(byte) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                    result.push(byte);
                    i += 3;
                    continue;
                }
            }
            // Invalid/truncated sequence — preserve the '%' literally
            result.push(b'%');
            i += 1;
            continue;
        } else if bytes[i] == b'+' {
            result.push(b' ');
            i += 1;
            continue;
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
}

/// Authentication middleware for protected routes.
/// Validates JWT Bearer token (from header or query param) and injects claims into request extensions.
pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_token(&req)
        .ok_or_else(|| AppError::AuthError("Missing authentication credentials".to_string()))?;

    let claims = state.auth_service.validate_access_token(&token)?;

    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

/// Authorization middleware that restricts access to Admin and Developer roles.
/// Must be applied after `require_auth`.
pub async fn require_write_access(req: Request, next: Next) -> Result<Response, AppError> {
    let claims = req
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::AuthError("Missing authentication".to_string()))?;

    match claims.role.to_ascii_lowercase().as_str() {
        "admin" | "developer" => {}
        _ => {
            return Err(AppError::Forbidden(
                "Insufficient permissions: write access required".to_string(),
            ));
        }
    }

    Ok(next.run(req).await)
}

/// Authorization middleware that restricts access to Admin role only.
/// Used for destructive operations (delete VM, unregister plugin).
/// Must be applied after `require_auth`.
pub async fn require_admin(req: Request, next: Next) -> Result<Response, AppError> {
    let claims = req
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::AuthError("Missing authentication".to_string()))?;

    if claims.role.to_ascii_lowercase() != "admin" {
        return Err(AppError::Forbidden(
            "Insufficient permissions: admin access required".to_string(),
        ));
    }

    Ok(next.run(req).await)
}
