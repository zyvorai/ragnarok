use axum::{extract::State, response::Json, Extension};

use crate::error::AppError;
use crate::services::auth_service::Claims;
use crate::services::settings_service::{LdapSettingsResponse, SettingsService, UpdateLdapSettingsRequest};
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
