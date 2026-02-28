use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::header::AUTHORIZATION,
};
use crate::error::AppError;
use crate::AppState;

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

    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
