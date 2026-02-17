use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::models::{LoginRequest, LoginResponse, RefreshTokenRequest};
use crate::AppState;
use crate::error::AppError;

/// User login endpoint
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    tracing::info!("Login attempt for user: {}", payload.username);

    // Authenticate user and generate tokens
    let login_response = state.auth_service
        .authenticate(&payload.username, &payload.password)
        .await?;

    tracing::info!("User {} logged in successfully", payload.username);

    Ok(Json(login_response))
}

/// Token refresh endpoint
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Token refresh requested");

    // Refresh the access token
    let new_token = state.auth_service
        .refresh(&payload.refresh_token)
        .await?;

    Ok(Json(json!({
        "token": new_token,
    })))
}
