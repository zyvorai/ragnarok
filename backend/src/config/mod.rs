use anyhow::Result;
use std::env;

#[derive(Debug, Clone)]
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
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let environment = env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string());
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

        if environment != "development" && jwt_secret == "dev-secret-change-in-production" {
            tracing::warn!("JWT_SECRET must be changed in {} environment", environment);
            return Err(anyhow::anyhow!(
                "JWT_SECRET must be set to a strong secret in {} environment. \
                 The default development value is not allowed outside of development.",
                environment
            ));
        }

        tracing::debug!("Config: environment={}", environment);

        let cors_origins = env::var("CORS_ORIGINS")
            .map(|s| s.split(',').map(|o| o.trim().to_string()).collect())
            .unwrap_or_else(|_| vec!["http://localhost:3000".to_string()]);

        let port: u16 = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()?;
        let kube_config_path = env::var("KUBE_CONFIG_PATH").ok();
        let log_level = env::var("KUBEVM_LOG_LEVEL")
            .or_else(|_| env::var("RUST_LOG"))
            .unwrap_or_else(|_| "info".to_string());
        let prometheus_url = env::var("PROMETHEUS_URL")
            .unwrap_or_else(|_| "http://prometheus-operated.monitoring:9090".to_string());
        let token_expiry: i64 = env::var("TOKEN_EXPIRY")
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .unwrap_or(3600);
        let default_namespace = env::var("DEFAULT_NAMESPACE")
            .unwrap_or_else(|_| "default".to_string());
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/kubevm".to_string());

        tracing::debug!("Config: port={}", port);
        tracing::debug!("Config: log_level={}", log_level);
        tracing::debug!("Config: default_namespace={}", default_namespace);
        tracing::debug!("Config: prometheus_url={}", prometheus_url);
        tracing::debug!("Config: cors_origins={:?}", cors_origins);
        tracing::debug!("Config: token_expiry={}s", token_expiry);
        tracing::debug!("Config: kube_config_path={:?}", kube_config_path);
        tracing::debug!("Config: database_url is {}", if database_url.contains("localhost") { "local" } else { "remote" });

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
        })
    }

    pub fn is_production(&self) -> bool {
        self.environment == "production"
    }
}
