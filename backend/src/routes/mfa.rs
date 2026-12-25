// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{Extension, Json, extract::State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::AppState;
use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::services::mfa_service::{generate_totp_secret, verify_totp};

#[derive(Debug, Deserialize)]
pub struct MfaConfirmRequest {
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct MfaSetupResponse {
    pub secret: String,
    pub otpauth_url: String,
}

/// Begin MFA setup (returns secret + otpauth URL; not enabled until confirmed).
pub async fn mfa_setup(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<MfaSetupResponse>, AppError> {
    let (secret, url) = generate_totp_secret(&claims.username, "Ragnarok")?;
    state
        .auth_service
        .set_mfa_secret(&claims.username, &secret, false)
        .await?;
    Ok(Json(MfaSetupResponse {
        secret,
        otpauth_url: url,
    }))
}

/// Confirm MFA with a valid TOTP code and enable MFA for the user.
pub async fn mfa_confirm(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<MfaConfirmRequest>,
) -> Result<Json<Value>, AppError> {
    let secret = state
        .auth_service
        .mfa_secret_for_user(&claims.username)
        .await?;
    if !verify_totp(&secret, payload.code.trim())? {
        return Err(AppError::AuthError("Invalid MFA code".to_string()));
    }
    state
        .auth_service
        .set_mfa_enabled(&claims.username, true)
        .await?;
    Ok(Json(json!({ "mfa_enabled": true })))
}

/// Disable MFA (requires current TOTP code).
pub async fn mfa_disable(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<MfaConfirmRequest>,
) -> Result<Json<Value>, AppError> {
    let secret = state
        .auth_service
        .mfa_secret_for_user(&claims.username)
        .await?;
    if !secret.is_empty() && !verify_totp(&secret, payload.code.trim())? {
        return Err(AppError::AuthError("Invalid MFA code".to_string()));
    }
    state.auth_service.disable_mfa(&claims.username).await?;
    Ok(Json(json!({ "mfa_enabled": false })))
}

/// MFA status for the current user.
pub async fn mfa_status(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Value>, AppError> {
    let enabled = state
        .auth_service
        .mfa_enabled_for_user(&claims.username)
        .await?;
    let remaining = state
        .auth_service
        .backup_codes_remaining(&claims.username)
        .await?;
    Ok(Json(json!({
        "mfa_enabled": enabled,
        "backup_codes_remaining": remaining,
    })))
}

/// Generate one-time backup codes (requires MFA enabled). Plaintext returned once.
pub async fn mfa_backup_codes_generate(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<MfaConfirmRequest>,
) -> Result<Json<Value>, AppError> {
    if !state
        .auth_service
        .mfa_enabled_for_user(&claims.username)
        .await?
    {
        return Err(AppError::ValidationError(
            "Enable MFA before generating backup codes".to_string(),
        ));
    }
    if !state
        .auth_service
        .verify_mfa_code(&claims.username, payload.code.trim())
        .await?
    {
        return Err(AppError::AuthError("Invalid MFA code".to_string()));
    }
    let codes = state
        .auth_service
        .generate_backup_codes(&claims.username)
        .await?;
    Ok(Json(json!({ "codes": codes })))
}
