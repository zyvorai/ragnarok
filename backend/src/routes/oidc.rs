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

#[derive(Debug, Clone, Default)]
struct DiscoveredEndpoints {
    authorization_endpoint: Option<String>,
    token_endpoint: Option<String>,
    userinfo_endpoint: Option<String>,
    source: &'static str,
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

/// Keycloak-compatible path layout when discovery is unavailable.
/// Auth0-style `{issuer}/authorize` / `{issuer}/oauth/token` breaks Keycloak.
fn keycloak_fallback(issuer: &str) -> DiscoveredEndpoints {
    let base = issuer.trim_end_matches('/');
    DiscoveredEndpoints {
        authorization_endpoint: Some(format!("{base}/protocol/openid-connect/auth")),
        token_endpoint: Some(format!("{base}/protocol/openid-connect/token")),
        userinfo_endpoint: Some(format!("{base}/protocol/openid-connect/userinfo")),
        source: "keycloak_paths",
    }
}

async fn fetch_discovery(issuer: &str) -> DiscoveredEndpoints {
    let base = issuer.trim_end_matches('/');
    let url = format!("{base}/.well-known/openid-configuration");
    let http = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
    {
        Ok(c) => c,
        Err(_) => return keycloak_fallback(issuer),
    };
    match http.get(&url).send().await {
        Ok(res) if res.status().is_success() => {
            match res.json::<Value>().await {
                Ok(doc) => DiscoveredEndpoints {
                    authorization_endpoint: doc
                        .get("authorization_endpoint")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    token_endpoint: doc
                        .get("token_endpoint")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    userinfo_endpoint: doc
                        .get("userinfo_endpoint")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    source: "discovery",
                },
                Err(_) => keycloak_fallback(issuer),
            }
        }
        _ => keycloak_fallback(issuer),
    }
}

/// Prefer explicit env, else Keycloak path layout (no network). Discovery is only
/// used for the operator `/auth/oidc/discovery` probe.
fn endpoints_for_exchange(state: &AppState, issuer: &str) -> DiscoveredEndpoints {
    let fallback = keycloak_fallback(issuer);
    DiscoveredEndpoints {
        authorization_endpoint: state
            .config
            .oidc_authorization_endpoint
            .clone()
            .or(fallback.authorization_endpoint),
        token_endpoint: state
            .config
            .oidc_token_endpoint
            .clone()
            .or(fallback.token_endpoint),
        userinfo_endpoint: state
            .config
            .oidc_userinfo_endpoint
            .clone()
            .or(fallback.userinfo_endpoint),
        source: "config_or_keycloak_paths",
    }
}

pub fn authorization_endpoint_for_config(state: &AppState) -> Option<String> {
    endpoints_for_exchange(state, state.config.oidc_issuer.as_deref().unwrap_or("")).authorization_endpoint
}

/// Public helper for authorize URL construction (auth_config) — non-blocking.
pub async fn resolve_authorization_endpoint(state: &AppState) -> Option<String> {
    authorization_endpoint_for_config(state)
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

    let endpoints = endpoints_for_exchange(state, issuer);

    let token_endpoint = endpoints
        .token_endpoint
        .ok_or_else(|| AppError::ValidationError("OIDC token endpoint missing".into()))?;

    let userinfo_endpoint = endpoints
        .userinfo_endpoint
        .ok_or_else(|| AppError::ValidationError("OIDC userinfo endpoint missing".into()))?;

    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client: {e}")))?;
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

    if !user_res.status().is_success() {
        let body = user_res.text().await.unwrap_or_default();
        return Err(AppError::AuthError(format!(
            "OIDC userinfo failed: {}",
            body
        )));
    }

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

/// Discovery helper for operators / Settings UI — fetches IdP well-known when possible.
pub async fn oidc_discovery(State(state): State<AppState>) -> Json<Value> {
    let issuer = state.config.oidc_issuer.clone().unwrap_or_default();
    let configured = state.config.oidc_issuer.is_some() && state.config.oidc_client_id.is_some();

    if issuer.is_empty() {
        return Json(json!({
            "configured": false,
            "ok": false,
            "message": "OIDC issuer is not configured",
            "issuer": "",
            "authorization_endpoint": state.config.oidc_authorization_endpoint,
            "token_endpoint": state.config.oidc_token_endpoint,
            "userinfo_endpoint": state.config.oidc_userinfo_endpoint,
            "client_id": state.config.oidc_client_id,
            "redirect_uri": state.config.oidc_redirect_uri,
            "client_secret_set": state.config.oidc_client_secret.is_some(),
            "admin_groups": state.config.oidc_admin_groups,
            "developer_groups": state.config.oidc_developer_groups,
        }));
    }

    let live = fetch_discovery(&issuer).await;
    let ok = live.source == "discovery"
        && live.authorization_endpoint.is_some()
        && live.token_endpoint.is_some();

    Json(json!({
        "configured": configured,
        "ok": ok,
        "message": if ok {
            "Discovery succeeded"
        } else if live.source == "keycloak_paths" {
            "Well-known discovery failed; using Keycloak path fallback"
        } else {
            "Discovery incomplete"
        },
        "source": live.source,
        "issuer": issuer,
        "authorization_endpoint": state.config.oidc_authorization_endpoint
            .clone()
            .or(live.authorization_endpoint),
        "token_endpoint": state.config.oidc_token_endpoint
            .clone()
            .or(live.token_endpoint),
        "userinfo_endpoint": state.config.oidc_userinfo_endpoint
            .clone()
            .or(live.userinfo_endpoint),
        "client_id": state.config.oidc_client_id,
        "redirect_uri": state.config.oidc_redirect_uri,
        "client_secret_set": state.config.oidc_client_secret.is_some(),
        "admin_groups": state.config.oidc_admin_groups,
        "developer_groups": state.config.oidc_developer_groups,
    }))
}
