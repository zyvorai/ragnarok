use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method, StatusCode},
    middleware as axum_mw,
    response::Json,
    routing::{delete, get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use ragnarok::{config, error, kube, middleware, routes, services, AppState};

use config::Config;
use error::Result;
use services::{
    AuthService, ConsoleService, EventService, MetricsService, MigrationService, NetworkService,
    PluginService, StorageService, TopologyService, VmService,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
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

    // Initialize services
    let vm_service = VmService::new().await?;
    let network_service = NetworkService::new().await?;
    let storage_service = StorageService::new().await?;
    let metrics_service = MetricsService::new(config.prometheus_url.clone());
    let auth_service = AuthService::new(config.jwt_secret.clone(), config.token_expiry);
    auth_service.load_users_from_env().await?;
    let console_service = ConsoleService::new().await?;
    let event_service = EventService::new().await?;
    let migration_service = MigrationService::new().await?;
    let topology_service = TopologyService::new().await?;
    let plugin_service = PluginService::new();
    plugin_service.init_builtin_plugins().await;
    let ai_state = routes::ai::AiState::new();
    tracing::info!("All services initialized");
    let config = Arc::new(config);
    let app_state = AppState {
        vm_service: Arc::new(vm_service),
        network_service: Arc::new(network_service),
        storage_service: Arc::new(storage_service),
        metrics_service: Arc::new(metrics_service),
        auth_service: Arc::new(auth_service),
        console_service: Arc::new(console_service),
        event_service: Arc::new(event_service),
        migration_service: Arc::new(migration_service),
        topology_service: Arc::new(topology_service),
        plugin_service: Arc::new(plugin_service),
        ai_state,
        config: config.clone(),
        login_rate_limiter: routes::auth::LoginRateLimiter::default(),
    };

    let cors = {
        let mut cors = CorsLayer::new()
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::PATCH,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

        if config.cors_origins.iter().any(|o| o == "*") {
            tracing::warn!("CORS: Using wildcard origin '*' (development only)");
            cors = cors
                .allow_origin(tower_http::cors::Any)
                .allow_credentials(false);
        } else {
            let origins: Vec<HeaderValue> = config
                .cors_origins
                .iter()
                .filter_map(|o| o.parse().ok())
                .collect();
            cors = cors.allow_origin(origins);
        }
        cors
    };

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
        .layer(DefaultBodyLimit::max(1024 * 1024)) // 1MB
        .with_state(app_state);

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
    // AI routes - split into read and write
    let (ai_read_routes, ai_write_routes) = routes::ai::ai_routes();

    // Write routes - require Admin or Developer role
    let write_routes = Router::new()
        .route("/vms", post(routes::vms::create_vm))
        .route("/vms/bulk", post(routes::bulk::bulk_vm_action))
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
        .route(
            "/vms/{id}/migrate",
            post(routes::migrations::migrate_vm),
        )
        .route(
            "/vms/{id}/baseline",
            post(routes::vms::set_vm_baseline),
        )
        .route(
            "/migrations/{name}",
            delete(routes::migrations::cancel_migration),
        )
        .route("/plugins", post(routes::plugins::register_plugin))
        .route(
            "/plugins/{id}",
            delete(routes::plugins::unregister_plugin),
        )
        .route(
            "/plugins/{id}/toggle",
            post(routes::plugins::toggle_plugin),
        )
        .nest("/ai", ai_write_routes)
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
        .route("/vms/{id}/console", get(routes::console::console_handler))
        .route("/vms/{id}/state", get(routes::vms::get_vm_state))
        .route("/vms/{id}/root-cause", get(routes::vms::get_vm_root_cause))
        .route("/vms/{id}/changes", get(routes::vms::get_vm_changes))
        .route("/vms/{id}/drift", get(routes::vms::get_vm_drift))
        .route("/vms/{id}/topology", get(routes::vms::get_vm_topology))
        .route("/topology", get(routes::vms::get_cluster_topology))
        .route("/migrations", get(routes::migrations::list_migrations))
        .route(
            "/migrations/{name}",
            get(routes::migrations::get_migration),
        )
        .route(
            "/vms/{id}/security",
            get(routes::vms::get_vm_security),
        )
        .route("/security/report", get(routes::vms::get_cluster_security))
        .route("/vms/{id}/yaml", get(routes::vms::get_vm_yaml))
        .route("/vms/{id}/pod", get(routes::vms::get_vm_pod))
        .route(
            "/metrics/capacity",
            get(routes::metrics::get_capacity_forecast),
        )
        .route("/incidents", get(routes::metrics::get_incidents))
        .route("/vms/{id}/guest", get(routes::vms::get_vm_guest_info))
        .route(
            "/vms/{id}/network-debug",
            get(routes::vms::get_vm_network_debug),
        )
        .route(
            "/vms/{id}/storage-intelligence",
            get(routes::vms::get_vm_storage_intelligence),
        )
        .route("/plugins", get(routes::plugins::list_plugins))
        .route("/plugins/{id}", get(routes::plugins::get_plugin))
        .nest("/ai", ai_read_routes);

    // All protected routes require authentication
    let protected = Router::new()
        .merge(write_routes)
        .merge(read_routes)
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

    (status_code, Json(checks))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("Failed to install Ctrl+C handler: {}", e);
            // Fall back to pending — shutdown will rely on SIGTERM instead
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => { signal.recv().await; }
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
}
