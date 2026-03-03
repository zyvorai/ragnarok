use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::AppState;
use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};

/// Authentication middleware for protected routes.
/// Validates JWT Bearer token and injects claims into request extensions.
pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let method = req.method().clone();
    let uri = req.uri().path().to_string();
    tracing::debug!("Auth check: {} {}", method, uri);

    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            tracing::debug!("Auth rejected: missing Authorization header for {} {}", method, uri);
            AppError::AuthError("Missing authorization header".to_string())
        })?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| {
            tracing::debug!("Auth rejected: invalid header format for {} {}", method, uri);
            AppError::AuthError("Invalid authorization header format".to_string())
        })?;

    tracing::debug!("Validating bearer token for {} {}", method, uri);
    let claims = state.auth_service.validate_token(token)?;

    tracing::debug!("Token decoded: user={} role={} type={} exp={}", claims.username, claims.role, claims.token_type, claims.exp);
    if claims.token_type != "access" {
        tracing::debug!("Auth rejected: wrong token type '{}' for {} {}", claims.token_type, method, uri);
        return Err(AppError::AuthError(
            "Invalid token type".to_string(),
        ));
    }

    tracing::debug!("Auth OK: user={} role={} {} {}", claims.sub, claims.role, method, uri);
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

/// Authorization middleware that restricts access to Admin and Developer roles.
/// Must be applied after `require_auth`.
pub async fn require_write_access(
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let uri = req.uri().path().to_string();
    tracing::debug!("Write access check for path={}", uri);
    let claims = req
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| {
            tracing::debug!("Write access check: no Claims in request extensions for {}", uri);
            AppError::AuthError("Missing authentication".to_string())
        })?;

    match claims.role.as_str() {
        "Admin" | "Developer" => {
            tracing::debug!("Write access granted: user={} role={} path={}", claims.sub, claims.role, uri);
        }
        _ => {
            tracing::debug!("Write access denied: user={} role={} path={}", claims.sub, claims.role, uri);
            return Err(AppError::Forbidden(
                "Insufficient permissions: write access required".to_string(),
            ));
        }
    }

    Ok(next.run(req).await)
}

