// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use anyhow::Result;
use std::env;

use crate::middleware::client_ip::{TrustedProxyCidr, parse_trusted_proxies};

#[derive(Clone)]
pub struct Config {
    pub environment: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub log_level: String,
    pub cors_origins: Vec<String>,
    pub token_expiry: i64,
    pub default_namespace: String,
    pub rate_limit_per_minute: usize,
    pub shutdown_timeout_secs: u64,
    /// Reverse proxies allowed to set `X-Forwarded-For`/`X-Real-IP` for rate limiting.
    /// Env: `RAGNAROK_TRUSTED_PROXIES` — comma-separated CIDRs or bare IPs; empty (default)
    /// trusts nothing, so rate limiters key off the raw TCP peer address as before.
    pub trusted_proxies: Vec<TrustedProxyCidr>,
    // OIDC / SSO (optional)
    pub oidc_issuer: Option<String>,
    pub oidc_client_id: Option<String>,
    pub oidc_redirect_uri: Option<String>,
    /// Full authorization URL template, or base path appended to issuer when unset.
    pub oidc_authorization_endpoint: Option<String>,
    pub oidc_token_endpoint: Option<String>,
    pub oidc_userinfo_endpoint: Option<String>,
    pub oidc_client_secret: Option<String>,
    /// LDAP directory auth (`RAGNAROK_LDAP_URL`, `RAGNAROK_LDAP_BASE_DN`, `RAGNAROK_LDAP_USER_FILTER`).
    pub ldap_enabled: bool,
    pub ldap_url: Option<String>,
    pub ldap_base_dn: Option<String>,
    /// e.g. `(uid={username})` or `(&(uid={username})(objectClass=person))`
    pub ldap_user_filter: String,
    pub ldap_default_role: crate::models::Role,
    /// Comma-separated OIDC group names mapped to Admin / Developer (checked against `groups` claim).
    pub oidc_admin_groups: Vec<String>,
    pub oidc_developer_groups: Vec<String>,
    // TLS
    pub tls_enabled: bool,
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
    pub https_port: u16,
    /// License key unlocking the deployment past the keyless 30-day trial (see
    /// `crate::licensing`). Unset means the trial clock applies. Env: `RAGNAROK_LICENSE_KEY`
    /// (Helm: `license.key` / `license.existingSecret`).
    pub license_key: Option<String>,
}

// Custom Debug that redacts secrets
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("environment", &self.environment)
            .field("port", &self.port)
            .field("database_url", &"[REDACTED]")
            .field("jwt_secret", &"[REDACTED]")
            .field("log_level", &self.log_level)
            .field("cors_origins", &self.cors_origins)
            .field("token_expiry", &self.token_expiry)
            .field("default_namespace", &self.default_namespace)
            .field("rate_limit_per_minute", &self.rate_limit_per_minute)
            .field("shutdown_timeout_secs", &self.shutdown_timeout_secs)
            .field("oidc_issuer", &self.oidc_issuer)
            .field("oidc_client_id", &self.oidc_client_id)
            .field("oidc_redirect_uri", &self.oidc_redirect_uri)
            .field(
                "oidc_authorization_endpoint",
                &self.oidc_authorization_endpoint,
            )
            .field("oidc_token_endpoint", &self.oidc_token_endpoint)
            .field(
                "oidc_client_secret",
                &self.oidc_client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("tls_enabled", &self.tls_enabled)
            .field("tls_cert_path", &self.tls_cert_path)
            .field("tls_key_path", &self.tls_key_path)
            .field("https_port", &self.https_port)
            .field(
                "license_key",
                &self
                    .license_key
                    .as_ref()
                    .map(|_| "[REDACTED]")
                    .unwrap_or("[unset -- keyless trial]"),
            )
            .finish()
    }
}

/// First non-empty env among `keys` (trimmed). Used for dual-prefix OIDC vars.
fn env_first(keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Ok(v) = env::var(key) {
            let t = v.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let environment = env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string());

        let jwt_secret = if environment == "development" {
            env::var("JWT_SECRET").unwrap_or_else(|_| {
                tracing::warn!("JWT_SECRET not set, using generated dev-only secret");
                // Generate a random secret for development so it's not a known value
                format!("dev-{}", uuid::Uuid::new_v4())
            })
        } else {
            env::var("JWT_SECRET").map_err(|_| {
                anyhow::anyhow!(
                    "JWT_SECRET environment variable is required in {} environment",
                    environment
                )
            })?
        };

        let cors_origins = env::var("CORS_ORIGINS")
            .map(|s| s.split(',').map(|o| o.trim().to_string()).collect())
            .unwrap_or_else(|_| vec!["http://localhost:3000".to_string()]);

        if environment != "development" && cors_origins.iter().any(|o| o == "*") {
            anyhow::bail!(
                "CORS wildcard origin '*' is not allowed in {} environment. Set CORS_ORIGINS to specific origins.",
                environment
            );
        }

        let port: u16 = env::var("PORT")
            .unwrap_or_else(|_| "5010".to_string())
            .parse()?;
        let log_level = env::var("RAGNAROK_LOG_LEVEL")
            .or_else(|_| env::var("RUST_LOG"))
            .unwrap_or_else(|_| "info".to_string());
        let token_expiry: i64 = env::var("TOKEN_EXPIRY")
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .unwrap_or(3600);
        if !(60..=86400).contains(&token_expiry) {
            anyhow::bail!(
                "TOKEN_EXPIRY must be between 60 and 86400 seconds, got {}",
                token_expiry
            );
        }
        let default_namespace =
            env::var("DEFAULT_NAMESPACE").unwrap_or_else(|_| "default".to_string());
        let database_url =
            env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:ragnarok.db?mode=rwc".to_string());

        let rate_limit_per_minute: usize = env::var("RAGNAROK_RATE_LIMIT_PER_MINUTE")
            .unwrap_or_else(|_| "120".to_string())
            .parse()
            .unwrap_or(120);
        let shutdown_timeout_secs: u64 = env::var("RAGNAROK_SHUTDOWN_TIMEOUT")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap_or(30);

        let tls_enabled = env::var("TLS_ENABLED")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false); // TLS off by default; enable for standalone deployments
        let tls_cert_path = env::var("TLS_CERT_PATH").ok();
        let tls_key_path = env::var("TLS_KEY_PATH").ok();
        let https_port: u16 = env::var("HTTPS_PORT")
            .unwrap_or_else(|_| "8443".to_string())
            .parse()
            .unwrap_or(8443);
        // Prefer RAGNAROK_OIDC_* (documented); fall back to unprefixed OIDC_* (legacy).
        let oidc_issuer = env_first(&["RAGNAROK_OIDC_ISSUER", "OIDC_ISSUER"]);
        let oidc_client_id = env_first(&["RAGNAROK_OIDC_CLIENT_ID", "OIDC_CLIENT_ID"]);
        let oidc_redirect_uri = env_first(&["RAGNAROK_OIDC_REDIRECT_URI", "OIDC_REDIRECT_URI"]);
        let oidc_authorization_endpoint = env_first(&[
            "RAGNAROK_OIDC_AUTHORIZATION_ENDPOINT",
            "OIDC_AUTHORIZATION_ENDPOINT",
        ]);
        let oidc_token_endpoint =
            env_first(&["RAGNAROK_OIDC_TOKEN_ENDPOINT", "OIDC_TOKEN_ENDPOINT"]);
        let oidc_userinfo_endpoint =
            env_first(&["RAGNAROK_OIDC_USERINFO_ENDPOINT", "OIDC_USERINFO_ENDPOINT"]);
        let oidc_client_secret = env_first(&["RAGNAROK_OIDC_CLIENT_SECRET", "OIDC_CLIENT_SECRET"]);
        let ldap_enabled = env::var("RAGNAROK_LDAP_ENABLED")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);
        let ldap_url = env::var("RAGNAROK_LDAP_URL").ok();
        let ldap_base_dn = env::var("RAGNAROK_LDAP_BASE_DN").ok();
        let ldap_user_filter = env::var("RAGNAROK_LDAP_USER_FILTER")
            .unwrap_or_else(|_| "(uid={username})".to_string());
        let ldap_role_str =
            env::var("RAGNAROK_LDAP_DEFAULT_ROLE").unwrap_or_else(|_| "viewer".to_string());
        let ldap_default_role = if ldap_role_str.eq_ignore_ascii_case("admin") {
            crate::models::Role::Admin
        } else if ldap_role_str.eq_ignore_ascii_case("developer") {
            crate::models::Role::Developer
        } else {
            crate::models::Role::Viewer
        };
        let oidc_admin_groups: Vec<String> = env::var("RAGNAROK_OIDC_ADMIN_GROUPS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let oidc_developer_groups: Vec<String> = env::var("RAGNAROK_OIDC_DEVELOPER_GROUPS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let trusted_proxies =
            parse_trusted_proxies(&env::var("RAGNAROK_TRUSTED_PROXIES").unwrap_or_default());

        let license_key = env::var("RAGNAROK_LICENSE_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Ok(Config {
            environment,
            port,
            database_url,
            jwt_secret,
            log_level,
            cors_origins,
            token_expiry,
            default_namespace,
            rate_limit_per_minute,
            shutdown_timeout_secs,
            trusted_proxies,
            oidc_issuer,
            oidc_client_id,
            oidc_redirect_uri,
            oidc_authorization_endpoint,
            oidc_token_endpoint,
            oidc_userinfo_endpoint,
            oidc_client_secret,
            ldap_enabled,
            ldap_url,
            ldap_base_dn,
            ldap_user_filter,
            ldap_default_role,
            oidc_admin_groups,
            oidc_developer_groups,
            tls_enabled,
            tls_cert_path,
            tls_key_path,
            https_port,
            license_key,
        })
    }

    pub fn is_production(&self) -> bool {
        self.environment == "production"
    }
}
