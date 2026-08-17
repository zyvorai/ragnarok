// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Query, State},
    response::Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::models::LoginResponse;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct OidcCallbackQuery {
    pub code: String,
    #[serde(default)]
    pub state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OidcTokenRequest {
    pub code: String,
    #[serde(default)]
    pub state: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TokenResponse {
    access_token: String,
    id_token: Option<String>,
    token_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    sub: Option<String>,
    email: Option<String>,
    preferred_username: Option<String>,
    name: Option<String>,
    #[serde(default)]
    groups: Option<serde_json::Value>,
}

fn oidc_groups_from_claim(value: &Option<serde_json::Value>) -> Vec<String> {
    let Some(v) = value else {
        return vec![];
    };
    if let Some(arr) = v.as_array() {
        return arr
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
    }
    v.as_str().map(|s| vec![s.to_string()]).unwrap_or_default()
}

fn resolve_oidc_role(state: &AppState, groups: &[String]) -> crate::models::Role {
    if groups
        .iter()
        .any(|g| state.config.oidc_admin_groups.iter().any(|a| a == g))
    {
        return crate::models::Role::Admin;
    }
    if groups
        .iter()
        .any(|g| state.config.oidc_developer_groups.iter().any(|d| d == g))
    {
        return crate::models::Role::Developer;
    }
    crate::models::Role::Viewer
}

/// Browser redirect target: exchange `code` and return JWT JSON.
pub async fn oidc_callback(
    State(state): State<AppState>,
    Query(query): Query<OidcCallbackQuery>,
) -> Result<Json<LoginResponse>, AppError> {
    exchange_code(&state, &query.code, query.state.as_deref()).await
}

/// SPA-friendly POST exchange (frontend sends authorization code).
pub async fn oidc_token(
    State(state): State<AppState>,
    Json(body): Json<OidcTokenRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    exchange_code(&state, &body.code, body.state.as_deref()).await
}

async fn exchange_code(
    state: &AppState,
    code: &str,
    _state_param: Option<&str>,
) -> Result<Json<LoginResponse>, AppError> {
    let issuer = state
        .config
        .oidc_issuer
        .as_deref()
        .ok_or_else(|| AppError::ValidationError("OIDC is not configured".to_string()))?;
    let client_id =
        state.config.oidc_client_id.as_deref().ok_or_else(|| {
            AppError::ValidationError("OIDC_CLIENT_ID is not configured".to_string())
        })?;
    let client_secret = state.config.oidc_client_secret.as_deref().ok_or_else(|| {
        AppError::ValidationError("OIDC_CLIENT_SECRET is not configured".to_string())
    })?;
    let redirect_uri = state.config.oidc_redirect_uri.as_deref().ok_or_else(|| {
        AppError::ValidationError("OIDC_REDIRECT_URI is not configured".to_string())
    })?;

    let token_endpoint = state
        .config
        .oidc_token_endpoint
        .clone()
        .unwrap_or_else(|| format!("{}/oauth/token", issuer.trim_end_matches('/')));

    let userinfo_endpoint = state
        .config
        .oidc_userinfo_endpoint
        .clone()
        .unwrap_or_else(|| format!("{}/userinfo", issuer.trim_end_matches('/')));

    let http = reqwest::Client::new();
    let token_res = http
        .post(&token_endpoint)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("client_id", client_id),
            ("client_secret", client_secret),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("OIDC token request failed: {}", e)))?;

    if !token_res.status().is_success() {
        let body = token_res.text().await.unwrap_or_default();
        return Err(AppError::AuthError(format!(
            "OIDC token exchange failed: {}",
            body
        )));
    }

    let tokens: TokenResponse = token_res
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Invalid OIDC token response: {}", e)))?;

    let user_res = http
        .get(&userinfo_endpoint)
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("OIDC userinfo failed: {}", e)))?;

    let profile: UserInfo = user_res
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Invalid OIDC userinfo: {}", e)))?;

    let email = profile.email.clone();
    let username = profile
        .preferred_username
        .or(email.clone())
        .or(profile.sub)
        .or(profile.name)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::AuthError("OIDC profile missing username".to_string()))?;

    let groups = oidc_groups_from_claim(&profile.groups);
    let role = resolve_oidc_role(state, &groups);
    let login = state
        .auth_service
        .authenticate_oidc_user(&username, email.as_deref(), role)
        .await?;

    Ok(Json(login))
}

/// JWKS discovery helper for operators.
pub async fn oidc_discovery(State(state): State<AppState>) -> Json<Value> {
    let issuer = state.config.oidc_issuer.clone().unwrap_or_default();
    Json(json!({
        "issuer": issuer,
        "authorization_endpoint": state.config.oidc_authorization_endpoint,
        "token_endpoint": state.config.oidc_token_endpoint,
        "userinfo_endpoint": state.config.oidc_userinfo_endpoint,
        "configured": state.config.oidc_issuer.is_some(),
    }))
}
