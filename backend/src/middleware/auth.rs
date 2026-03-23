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
    if let Some(header) = req.headers().get(AUTHORIZATION).and_then(|h| h.to_str().ok()) {
        if let Some(token) = header.strip_prefix("Bearer ") {
            return Some(token.to_string());
        }
    }
    // Fallback: query parameter (for WebSocket upgrade requests)
    req.uri()
        .query()
        .and_then(|q| {
            q.split('&')
                .find_map(|pair| pair.strip_prefix("token="))
        })
        .map(|t| t.to_string())
}

/// Authentication middleware for protected routes.
/// Validates JWT Bearer token (from header or query param) and injects claims into request extensions.
pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_token(&req)
        .ok_or_else(|| {
            AppError::AuthError("Missing authentication credentials".to_string())
        })?;

    let claims = state.auth_service.validate_token(&token)?;

    if claims.token_type != "access" {
        return Err(AppError::AuthError(
            "Invalid token type".to_string(),
        ));
    }

    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

/// Authorization middleware that restricts access to Admin and Developer roles.
/// Must be applied after `require_auth`.
pub async fn require_write_access(
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let claims = req
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| {
            AppError::AuthError("Missing authentication".to_string())
        })?;

    match claims.role.as_str() {
        "Admin" | "Developer" => {}
        _ => {
            return Err(AppError::Forbidden(
                "Insufficient permissions: write access required".to_string(),
            ));
        }
    }

    Ok(next.run(req).await)
}

