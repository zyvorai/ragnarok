use anyhow::Result;
use std::env;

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
            .finish()
    }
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
            .unwrap_or_else(|_| "8080".to_string())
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
        if token_expiry < 60 || token_expiry > 86400 {
            anyhow::bail!("TOKEN_EXPIRY must be between 60 and 86400 seconds, got {}", token_expiry);
        }
        let default_namespace =
            env::var("DEFAULT_NAMESPACE").unwrap_or_else(|_| "default".to_string());
        let database_url = if environment == "development" {
            env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://localhost/ragnarok".to_string())
        } else {
            env::var("DATABASE_URL").map_err(|_| {
                anyhow::anyhow!(
                    "DATABASE_URL environment variable is required in {} environment",
                    environment
                )
            })?
        };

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
