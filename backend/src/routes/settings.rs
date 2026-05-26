// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{extract::State, response::Json, Extension};

use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::middleware::permissions::{check_permission, Permission};
use crate::services::settings_service::{
    LdapSettingsResponse, SecuritySettingsResponse, SettingsService, UpdateLdapSettingsRequest,
    UpdateSecuritySettingsRequest,
};
use crate::AppState;

/// GET /settings/ldap — LDAP configuration (admin; passwords never returned).
pub async fn get_ldap_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<LdapSettingsResponse>, AppError> {
    require_admin_claim(&claims)?;
    let resp = SettingsService::get_ldap_settings(&state.db, &state.config).await?;
    Ok(Json(resp))
}

/// POST /settings/ldap/test — Verify LDAP connectivity (admin).
pub async fn test_ldap_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_admin_claim(&claims)?;
    let msg = SettingsService::test_ldap(&state.db, &state.config).await?;
    Ok(Json(serde_json::json!({ "status": "ok", "message": msg })))
}

/// PUT /settings/ldap — Update LDAP configuration stored in DB (admin).
pub async fn update_ldap_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<UpdateLdapSettingsRequest>,
) -> Result<Json<LdapSettingsResponse>, AppError> {
    require_admin_claim(&claims)?;
    let resp = SettingsService::update_ldap_settings(&state.db, &state.config, req).await?;
    Ok(Json(resp))
}

fn require_admin_claim(claims: &Claims) -> Result<(), AppError> {
    if claims.role != "Admin" {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    Ok(())
}

/// GET /settings/security — org security policy (require MFA).
pub async fn get_security_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<SecuritySettingsResponse>, AppError> {
    check_permission(&claims, Permission::SettingsAdmin)?;
    let resp = SettingsService::get_security_settings(&state.db).await?;
    Ok(Json(resp))
}

/// PUT /settings/security — update org security policy.
pub async fn update_security_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<UpdateSecuritySettingsRequest>,
) -> Result<Json<SecuritySettingsResponse>, AppError> {
    check_permission(&claims, Permission::SettingsAdmin)?;
    let resp = SettingsService::update_security_settings(&state.db, req).await?;
    Ok(Json(resp))
}
