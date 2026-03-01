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
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::AuthError("Missing authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::AuthError("Invalid authorization header format".to_string()))?;

    let claims = state.auth_service.validate_token(token)?;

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
        .ok_or_else(|| AppError::AuthError("Missing authentication".to_string()))?;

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

