use axum::{
    http::{header, HeaderValue, Method, StatusCode},
    middleware as axum_mw,
    response::Json,
    routing::{delete, get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use kubevm_studio_backend::{config, error, kube, middleware, routes, services, AppState};

use config::Config;
use error::Result;
use services::{
    AuthService, ConsoleService, MetricsService, NetworkService, StorageService, VmService,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration first (needed for log level)
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;

    // Initialize tracing with configured log level
    // Priority: RUST_LOG env (raw) > KUBEVM_LOG_LEVEL / RUST_LOG (via config)
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        format!(
            "kubevm_studio_backend={},tower_http={}",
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
    tracing::info!(
        " KubeVM Studio Backend v{}",
        env!("CARGO_PKG_VERSION")
    );
    tracing::info!("================================================");
    tracing::info!("Environment: {}", config.environment);
    tracing::info!("Log level: {}", config.log_level);
    tracing::info!(
        "Hint: set KUBEVM_LOG_LEVEL=debug for verbose output"
    );

    tracing::debug!("--- Configuration ---");
    tracing::debug!("  Port: {}", config.port);
    tracing::debug!("  Default namespace: {}", config.default_namespace);
    tracing::debug!("  Prometheus URL: {}", config.prometheus_url);
    tracing::debug!("  CORS origins: {:?}", config.cors_origins);
    tracing::debug!("  Token expiry: {}s", config.token_expiry);
    tracing::debug!("  Kube config: {:?}", config.kube_config_path);
    tracing::debug!("---------------------");

    // Initialize services
    tracing::debug!("Initializing services...");
    let vm_service = VmService::new().await?;
    tracing::debug!("VM service ready");
    let network_service = NetworkService::new().await?;
    tracing::debug!("Network service ready");
    let storage_service = StorageService::new().await?;
    tracing::debug!("Storage service ready");
    let metrics_service = MetricsService::new(config.prometheus_url.clone());
    tracing::debug!("Metrics service ready (prometheus={})", config.prometheus_url);
    let auth_service = AuthService::new(config.jwt_secret.clone(), config.token_expiry);
    tracing::debug!("Auth service ready (token_expiry={}s)", config.token_expiry);
    let console_service = ConsoleService::new().await?;
    tracing::debug!("Console service ready");
    let ai_state = routes::ai::AiState::new();
    tracing::debug!("AI services ready");
    tracing::info!("All services initialized");
    let config = Arc::new(config);
    let app_state = AppState {
        vm_service: Arc::new(vm_service),
        network_service: Arc::new(network_service),
        storage_service: Arc::new(storage_service),
        metrics_service: Arc::new(metrics_service),
        auth_service: Arc::new(auth_service),
        console_service: Arc::new(console_service),
        ai_state,
        config: config.clone(),
        login_rate_limiter: routes::auth::LoginRateLimiter::default(),
    };

    // Build CORS layer from configured origins
    tracing::debug!("Building CORS layer...");
    let cors = {
        let mut cors = CorsLayer::new()
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::PATCH,
            ])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                header::ACCEPT,
            ]);

        if config.cors_origins.iter().any(|o| o == "*") {
            tracing::debug!("CORS: allowing any origin (wildcard)");
            cors = cors.allow_origin(tower_http::cors::Any);
        } else {
            let origins: Vec<HeaderValue> = config
                .cors_origins
                .iter()
                .filter_map(|o| o.parse().ok())
                .collect();
            tracing::debug!("CORS: allowing {} specific origins", origins.len());
            cors = cors.allow_origin(origins);
        }
        cors
    };
    tracing::debug!("CORS layer configured");

    // Build application routes
    tracing::debug!("Building application router...");
    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        // API v1 routes
        .nest("/api/v1", api_v1_routes(app_state.clone()))
        // Apply middleware
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(cors)
        .with_state(app_state);
    tracing::debug!("Router built with all routes and middleware");

    // Bind server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on http://{}", addr);
    tracing::info!("Press Ctrl+C to stop the server");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    tracing::info!("Server shut down gracefully");
    Ok(())
}

fn api_v1_routes(app_state: AppState) -> Router<AppState> {
    // Write routes - require Admin or Developer role
    let write_routes = Router::new()
        .route("/vms", post(routes::vms::create_vm))
        .route("/vms/{id}", delete(routes::vms::delete_vm))
        .route("/vms/{id}/start", post(routes::vms::start_vm))
        .route("/vms/{id}/stop", post(routes::vms::stop_vm))
        .route("/vms/{id}/restart", post(routes::vms::restart_vm))
        .route("/vms/{id}/pause", post(routes::vms::pause_vm))
        .route("/vms/{id}/resume", post(routes::vms::resume_vm))
        .route("/vms/{id}/snapshot", post(routes::vms::snapshot_vm))
        .route("/vms/{id}/clone", post(routes::vms::clone_vm))
        .route("/vms/{id}/networks", post(routes::networks::attach_network))
        .route(
            "/vms/{id}/networks/{network_name}",
            delete(routes::networks::detach_network),
        )
        .route("/storage/volumes", post(routes::storage::create_volume))
        .route("/vms/{id}/volumes", post(routes::storage::attach_volume))
        .route(
            "/vms/{id}/volumes/{volume_name}",
            delete(routes::storage::detach_volume),
        )
        .route_layer(axum_mw::from_fn(middleware::require_write_access));

    // Read routes - any authenticated user
    let read_routes = Router::new()
        .route("/vms", get(routes::vms::list_vms))
        .route("/vms/{id}", get(routes::vms::get_vm))
        .route("/networks", get(routes::networks::list_networks))
        .route("/storage/volumes", get(routes::storage::list_volumes))
        .route("/vms/{id}/metrics", get(routes::metrics::get_vm_metrics))
        .route(
            "/metrics/cluster",
            get(routes::metrics::get_cluster_metrics),
        )
        .route("/vms/{id}/console", get(routes::console::console_handler));

    // AI routes - nested with their own auth
    let ai_routes = routes::ai::ai_routes();

    // All protected routes require authentication
    let protected = Router::new()
        .merge(write_routes)
        .merge(read_routes)
        .nest("/ai", ai_routes)
        .route_layer(axum_mw::from_fn_with_state(
            app_state,
            middleware::require_auth,
        ));

    // Public routes - no authentication required
    let public = Router::new()
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/refresh", post(routes::auth::refresh_token));

    Router::new().merge(protected).merge(public)
}

async fn health_check() -> (StatusCode, Json<serde_json::Value>) {
    tracing::debug!("Health check requested");
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "healthy",
            "version": env!("CARGO_PKG_VERSION"),
        })),
    )
}

async fn readiness_check() -> (StatusCode, Json<serde_json::Value>) {
    use serde_json::json;
    tracing::debug!("Readiness check requested");

    let mut checks = json!({
        "status": "ready",
        "checks": {}
    });

    // Check Kubernetes connectivity
    match crate::kube::create_client().await {
        Ok(_client) => {
            checks["checks"]["kubernetes"] = json!({
                "status": "ok",
                "message": "Connected to Kubernetes API"
            });
        }
        Err(_e) => {
            tracing::warn!("Readiness check: Kubernetes client unavailable: {}", _e);
            checks["checks"]["kubernetes"] = json!({
                "status": "error",
                "message": "Kubernetes connectivity check failed"
            });
            checks["status"] = json!("degraded");
        }
    }

    checks["checks"]["database"] = json!({
        "status": "skipped",
        "message": "Database not configured (optional)"
    });

    let status_code = if checks["status"] == "ready" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    tracing::debug!("Readiness check result: status={} code={}", checks["status"], status_code);
    (status_code, Json(checks))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { tracing::info!("Received Ctrl+C, shutting down..."); }
        _ = terminate => { tracing::info!("Received SIGTERM, shutting down..."); }
    }
}
