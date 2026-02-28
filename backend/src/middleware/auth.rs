use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::header::AUTHORIZATION,
};
use crate::error::AppError;
use crate::services::AuthService;
use std::sync::Arc;

#[allow(dead_code)]
pub async fn auth_middleware(
    State(auth_service): State<Arc<AuthService>>,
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

    let claims = auth_service.validate_token(token)?;

    // Store claims in request extensions for use in handlers
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
