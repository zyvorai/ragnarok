// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use anyhow::Result;
use std::env;

use crate::middleware::client_ip::{parse_trusted_proxies, TrustedProxyCidr};
use crate::models::vm::validate_vm_root_password;

#[derive(Clone)]
pub struct Config {
    pub environment: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub kube_config_path: Option<String>,
    pub log_level: String,
    pub prometheus_url: String,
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
    /// Optional Grafana root URL for dashboard embedding in the UI.
    pub grafana_url: Option<String>,
    /// Velero installation namespace (default `velero`).
    pub velero_namespace: String,
    /// Optional OpenAI-compatible API for NLP provisioning (`OPENAI_API_KEY` + `OPENAI_BASE_URL`).
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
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
    /// Scheduler webhook TLS (Kubernetes ValidatingWebhook expects HTTPS).
    pub webhook_tls_cert: Option<String>,
    pub webhook_tls_key: Option<String>,
    pub webhook_tls_port: u16,
    /// Server-wide plaintext root password injected into every new VM via cloud-init
    /// (`chpasswd`), used only when a create-VM request doesn't supply its own
    /// `initial_root_password`. `None` (the default) means: if the request also didn't
    /// supply one, a random per-VM password is generated instead — never a fixed value.
    /// Env: `RAGNAROK_VM_INITIAL_PASSWORD` — unset or empty means `None`.
    pub vm_initial_password: Option<String>,
    /// Optional Axiom dashboard URL for composite mode links (`AXIOM_DASHBOARD_URL`).
    pub axiom_dashboard_url: Option<String>,
    /// Shared secret the in-guest GuestKit agent must present on `/api/v1/guest-agents/register`.
    /// `None` (default) means registration is unauthenticated -- fine for a closed test cluster,
    /// but should be set in production. Env: `RAGNAROK_GUESTKIT_BOOTSTRAP_TOKEN`.
    pub guestkit_bootstrap_token: Option<String>,
    /// Cluster-internal base URL the guest agent pushes register/heartbeat/report to, baked
    /// into every VM's cloud-init. Env: `RAGNAROK_GUESTKIT_AGENT_BASE_URL`.
    pub guestkit_agent_base_url: String,
    /// Path to the baked-in `zyvor-guest-agent` Linux binary served at
    /// `/api/v1/guestkit/agent-binary/linux/amd64`. Env: `RAGNAROK_GUESTKIT_AGENT_BINARY_PATH`.
    pub guestkit_agent_binary_path: String,
    /// Path to a `zyvor-guest-agent.exe` Windows binary, if one has been separately built and
    /// baked in (unlike the Linux target, the deploy pipeline doesn't cross-build this) --
    /// served at `/api/v1/guestkit/agent-binary/windows/amd64`, 404s until provided. Env:
    /// `RAGNAROK_GUESTKIT_AGENT_BINARY_PATH_WINDOWS`.
    pub guestkit_agent_binary_path_windows: String,
    /// Whether `/api/v1/guest-agents/bootstrap` issues mTLS client certs (the agent binary
    /// calls this automatically after register; a `false` here just makes the endpoint
    /// unavailable, which the agent already treats as a soft-fail). Env:
    /// `RAGNAROK_GUESTKIT_MTLS_ENABLED` (default true).
    pub guestkit_mtls_enabled: bool,
    /// Directory holding the self-signed guest-agent CA + issued server cert (created on
    /// first use). Same ephemeral volume as the SQLite DB is fine -- losing it just means
    /// previously-issued agent certs stop verifying and those agents fall back to plain
    /// HTTP push automatically. Env: `RAGNAROK_GUESTKIT_CA_DIR`.
    pub guestkit_ca_dir: String,
    /// Port for the mTLS-only listener serving heartbeat/report once an agent has a client
    /// cert. Env: `RAGNAROK_GUESTKIT_MTLS_PORT`.
    pub guestkit_mtls_port: u16,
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
            .field("prometheus_url", &self.prometheus_url)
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
            .field("grafana_url", &self.grafana_url)
            .field("velero_namespace", &self.velero_namespace)
            .field(
                "openai_api_key",
                &self.openai_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("tls_enabled", &self.tls_enabled)
            .field("tls_cert_path", &self.tls_cert_path)
            .field("tls_key_path", &self.tls_key_path)
            .field("https_port", &self.https_port)
            .field(
                "vm_initial_password",
                &self
                    .vm_initial_password
                    .as_ref()
                    .map(|_| "[REDACTED]")
                    .unwrap_or("[disabled]"),
            )
            .field(
                "guestkit_bootstrap_token",
                &self
                    .guestkit_bootstrap_token
                    .as_ref()
                    .map(|_| "[REDACTED]")
                    .unwrap_or("[disabled]"),
            )
            .field("guestkit_agent_base_url", &self.guestkit_agent_base_url)
            .field(
                "license_key",
                &self.license_key.as_ref().map(|_| "[REDACTED]").unwrap_or(
                    "[unset -- keyless trial]",
                ),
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

fn validate_vm_env_password(s: &str) -> anyhow::Result<()> {
    validate_vm_root_password(s).map_err(|e| anyhow::anyhow!("RAGNAROK_VM_INITIAL_PASSWORD: {}", e))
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
        let kube_config_path = env::var("KUBE_CONFIG_PATH").ok();
        let log_level = env::var("RAGNAROK_LOG_LEVEL")
            .or_else(|_| env::var("RUST_LOG"))
            .unwrap_or_else(|_| "info".to_string());
        let prometheus_url = env::var("PROMETHEUS_URL")
            .unwrap_or_else(|_| "http://prometheus-operated.monitoring:9090".to_string());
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
        let webhook_tls_cert = env::var("RAGNAROK_WEBHOOK_TLS_CERT").ok();
        let webhook_tls_key = env::var("RAGNAROK_WEBHOOK_TLS_KEY").ok();
        let webhook_tls_port: u16 = env::var("RAGNAROK_WEBHOOK_TLS_PORT")
            .unwrap_or_else(|_| "8443".to_string())
            .parse()
            .unwrap_or(8443);

        // Prefer RAGNAROK_OIDC_* (documented); fall back to unprefixed OIDC_* (legacy).
        let oidc_issuer = env_first(&["RAGNAROK_OIDC_ISSUER", "OIDC_ISSUER"]);
        let oidc_client_id = env_first(&["RAGNAROK_OIDC_CLIENT_ID", "OIDC_CLIENT_ID"]);
        let oidc_redirect_uri = env_first(&["RAGNAROK_OIDC_REDIRECT_URI", "OIDC_REDIRECT_URI"]);
        let oidc_authorization_endpoint =
            env_first(&["RAGNAROK_OIDC_AUTHORIZATION_ENDPOINT", "OIDC_AUTHORIZATION_ENDPOINT"]);
        let oidc_token_endpoint =
            env_first(&["RAGNAROK_OIDC_TOKEN_ENDPOINT", "OIDC_TOKEN_ENDPOINT"]);
        let oidc_userinfo_endpoint =
            env_first(&["RAGNAROK_OIDC_USERINFO_ENDPOINT", "OIDC_USERINFO_ENDPOINT"]);
        let oidc_client_secret =
            env_first(&["RAGNAROK_OIDC_CLIENT_SECRET", "OIDC_CLIENT_SECRET"]);
        let grafana_url = env::var("GRAFANA_URL").ok();
        let velero_namespace =
            env::var("VELERO_NAMESPACE").unwrap_or_else(|_| "velero".to_string());
        let openai_api_key = env::var("OPENAI_API_KEY").ok();
        let openai_base_url = env::var("OPENAI_BASE_URL")
            .ok()
            .or_else(|| Some("https://api.openai.com/v1".to_string()));
        let openai_model = env::var("OPENAI_MODEL")
            .ok()
            .or_else(|| Some("gpt-4o-mini".to_string()));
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

        let vm_initial_password = match env::var("RAGNAROK_VM_INITIAL_PASSWORD") {
            Ok(s) => {
                let t = s.trim();
                if t.is_empty() {
                    None
                } else {
                    validate_vm_env_password(t)?;
                    Some(t.to_string())
                }
            }
            Err(_) => None,
        };

        let trusted_proxies =
            parse_trusted_proxies(&env::var("RAGNAROK_TRUSTED_PROXIES").unwrap_or_default());

        let axiom_dashboard_url = env::var("AXIOM_DASHBOARD_URL")
            .or_else(|_| env::var("AETHER_DASHBOARD_URL"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let guestkit_bootstrap_token = env::var("RAGNAROK_GUESTKIT_BOOTSTRAP_TOKEN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let guestkit_agent_base_url = env::var("RAGNAROK_GUESTKIT_AGENT_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                "http://ragnarok-backend.ragnarok.svc.cluster.local:5010".to_string()
            });
        let guestkit_agent_binary_path = env::var("RAGNAROK_GUESTKIT_AGENT_BINARY_PATH")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/opt/ragnarok/bin/zyvor-guest-agent".to_string());
        let guestkit_agent_binary_path_windows =
            env::var("RAGNAROK_GUESTKIT_AGENT_BINARY_PATH_WINDOWS")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "/opt/ragnarok/bin/zyvor-guest-agent.exe".to_string());
        let guestkit_mtls_enabled = env::var("RAGNAROK_GUESTKIT_MTLS_ENABLED")
            .map(|s| s.trim() != "false" && s.trim() != "0")
            .unwrap_or(true);
        let guestkit_ca_dir = env::var("RAGNAROK_GUESTKIT_CA_DIR")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/app/data/guestkit-ca".to_string());
        let guestkit_mtls_port = env::var("RAGNAROK_GUESTKIT_MTLS_PORT")
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(5011);

        let license_key = env::var("RAGNAROK_LICENSE_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Ok(Config {
            environment,
            port,
            database_url,
            jwt_secret,
            kube_config_path,
            log_level,
            prometheus_url,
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
            grafana_url,
            velero_namespace,
            openai_api_key,
            openai_base_url,
            openai_model,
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
            webhook_tls_cert,
            webhook_tls_key,
            webhook_tls_port,
            vm_initial_password,
            axiom_dashboard_url,
            guestkit_bootstrap_token,
            guestkit_agent_base_url,
            guestkit_agent_binary_path,
            guestkit_agent_binary_path_windows,
            guestkit_mtls_enabled,
            guestkit_ca_dir,
            guestkit_mtls_port,
            license_key,
        })
    }

    pub fn is_production(&self) -> bool {
        self.environment == "production"
    }
}
