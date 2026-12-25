// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::routing::get;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use ragnarok::{AppState, app, config, db, error};

use config::Config;
use error::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Install Rustls crypto provider before anything uses TLS (kube, sqlx, axum-server)
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    // Load configuration first (needed for log level)
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;

    // Initialize tracing with configured log level
    // Priority: RUST_LOG env (raw) > RAGNAROK_LOG_LEVEL / RUST_LOG (via config)
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        format!(
            "ragnarok={},tower_http={}",
            config.log_level,
            if config.log_level == "debug" || config.log_level == "trace" {
                "debug"
            } else {
                "warn"
            }
        )
        .into()
    });

    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("================================================");
    tracing::info!(" Ragnarok v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("================================================");
    tracing::info!("Environment: {}", config.environment);
    tracing::info!("Log level: {}", config.log_level);
    tracing::info!("Hint: set RAGNAROK_LOG_LEVEL=debug for verbose output");

    tracing::debug!("Config: {:?}", config);

    let db = db::connect_and_migrate(&config.database_url).await?;
    let state = AppState::new(config.clone(), db);
    state.auth_service.load_users_from_env().await?;
    let app = app::router(state);

    let shutdown_timeout = config.shutdown_timeout_secs;

    if config.tls_enabled {
        // ── HTTPS server ──
        let tls_config = build_tls_config(&config).await?;
        let https_addr = SocketAddr::from(([0, 0, 0, 0], config.https_port));

        tracing::info!("Listening on https://{}", https_addr);
        tracing::info!("Press Ctrl+C to stop the server");

        // Also spawn HTTP→HTTPS redirect on the HTTP port.
        // Health/readiness probes are served directly (not redirected) so that
        // Kubernetes probes work even when TLS is enabled.
        let http_addr = SocketAddr::from(([0, 0, 0, 0], config.port));
        let https_port = config.https_port;
        let redirect_shutdown = shutdown_signal(shutdown_timeout);
        tokio::spawn(async move {
            let redirect = axum::Router::new()
                .route(
                    "/health",
                    get(|| async {
                        axum::response::Json(serde_json::json!({"status": "healthy"}))
                    }),
                )
                .route(
                    "/ready",
                    get(|| async { axum::response::Json(serde_json::json!({"status": "ready"})) }),
                )
                .fallback(move |req: axum::extract::Request| async move {
                    let host = req
                        .headers()
                        .get("host")
                        .and_then(|h| h.to_str().ok())
                        .unwrap_or("localhost");
                    // Strip port from host if present
                    let hostname = host.split(':').next().unwrap_or(host);
                    let uri = req.uri();
                    let redirect_url = if https_port == 443 {
                        format!("https://{}{}", hostname, uri)
                    } else {
                        format!("https://{}:{}{}", hostname, https_port, uri)
                    };
                    axum::response::Redirect::permanent(&redirect_url)
                });
            let listener = tokio::net::TcpListener::bind(http_addr).await.unwrap();
            tracing::info!(
                "HTTP→HTTPS redirect on http://{} (health/ready served directly)",
                http_addr
            );
            axum::serve(listener, redirect)
                .with_graceful_shutdown(redirect_shutdown)
                .await
                .ok();
        });

        let handle = axum_server::Handle::new();
        let shutdown_handle = handle.clone();
        tokio::spawn(async move {
            shutdown_signal(shutdown_timeout).await;
            shutdown_handle
                .graceful_shutdown(Some(std::time::Duration::from_secs(shutdown_timeout)));
        });

        axum_server::bind_rustls(https_addr, tls_config)
            .handle(handle)
            .serve(app.into_make_service_with_connect_info::<std::net::SocketAddr>())
            .await?;
    } else {
        // ── Plain HTTP server ──
        let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
        tracing::info!("Binding HTTP listener on http://{}...", addr);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        tracing::info!("Listening on http://{}", addr);
        tracing::info!("Press Ctrl+C to stop the server");
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown_signal(shutdown_timeout))
        .await?;
    }

    tracing::info!("Server shut down gracefully");
    Ok(())
}

async fn shutdown_signal(timeout_secs: u64) {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("Failed to install Ctrl+C handler: {}", e);
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(e) => {
                tracing::error!("Failed to install SIGTERM handler: {}", e);
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { tracing::info!("Received Ctrl+C, shutting down..."); }
        _ = terminate => { tracing::info!("Received SIGTERM, shutting down..."); }
    }

    tracing::info!("Draining connections (timeout: {}s)...", timeout_secs);

    // Spawn a hard-exit task in case graceful drain takes too long
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(timeout_secs)).await;
        tracing::warn!(
            "Graceful shutdown timed out after {}s, forcing exit",
            timeout_secs
        );
        std::process::exit(1);
    });
}

async fn build_tls_config(
    config: &config::Config,
) -> Result<axum_server::tls_rustls::RustlsConfig> {
    use axum_server::tls_rustls::RustlsConfig;

    if let (Some(cert_path), Some(key_path)) = (&config.tls_cert_path, &config.tls_key_path) {
        tracing::info!(
            "Loading TLS cert from {} and key from {}",
            cert_path,
            key_path
        );
        let tls = RustlsConfig::from_pem_file(cert_path, key_path)
            .await
            .map_err(|e| error::AppError::ConfigError(format!("Failed to load TLS cert: {}", e)))?;
        Ok(tls)
    } else {
        tracing::info!("No TLS cert provided — generating self-signed certificate");
        let cert = rcgen::generate_simple_self_signed(vec![
            "localhost".to_string(),
            "ragnarok".to_string(),
            "ragnarok.local".to_string(),
            "0.0.0.0".to_string(),
        ])
        .map_err(|e| {
            error::AppError::ConfigError(format!("Failed to generate self-signed cert: {}", e))
        })?;

        let cert_pem = cert.cert.pem();
        let key_pem = cert.signing_key.serialize_pem();

        let tls = RustlsConfig::from_pem(cert_pem.into_bytes(), key_pem.into_bytes())
            .await
            .map_err(|e| error::AppError::ConfigError(format!("Failed to configure TLS: {}", e)))?;

        tracing::warn!("Using self-signed TLS certificate (browsers will show a warning)");
        Ok(tls)
    }
}
