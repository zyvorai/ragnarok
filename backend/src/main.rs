use axum::{
    routing::{get, post, delete},
    Router,
    http::{StatusCode, Method},
    response::Json,
};
use tower_http::{
    cors::{CorsLayer, Any},
    trace::TraceLayer,
    compression::CompressionLayer,
};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod routes;
mod kube;
mod models;
mod services;
mod middleware;
mod config;
mod error;
mod ai;

use crate::config::Config;
use crate::error::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kubevm_studio_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    dotenv::dotenv().ok();
    let config = Config::from_env()?;

    tracing::info!("Starting KubeVM Studio Backend v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("Environment: {}", config.environment);

    // Build CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
        .allow_headers(Any);

    // Build application routes
    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))

        // API v1 routes
        .nest("/api/v1", api_v1_routes())

        // Apply middleware
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(cors);

    // Bind server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn api_v1_routes() -> Router {
    Router::new()
        // VM routes
        .route("/vms", get(routes::vms::list_vms))
        .route("/vms", post(routes::vms::create_vm))
        .route("/vms/:id", get(routes::vms::get_vm))
        .route("/vms/:id", delete(routes::vms::delete_vm))
        .route("/vms/:id/start", post(routes::vms::start_vm))
        .route("/vms/:id/stop", post(routes::vms::stop_vm))
        .route("/vms/:id/restart", post(routes::vms::restart_vm))
        .route("/vms/:id/pause", post(routes::vms::pause_vm))
        .route("/vms/:id/resume", post(routes::vms::resume_vm))
        .route("/vms/:id/snapshot", post(routes::vms::snapshot_vm))
        .route("/vms/:id/clone", post(routes::vms::clone_vm))

        // Network routes
        .route("/networks", get(routes::networks::list_networks))
        .route("/vms/:id/networks", post(routes::networks::attach_network))

        // Storage routes
        .route("/storage/volumes", get(routes::storage::list_volumes))
        .route("/vms/:id/volumes", post(routes::storage::attach_volume))

        // Metrics routes
        .route("/vms/:id/metrics", get(routes::metrics::get_vm_metrics))
        .route("/metrics/cluster", get(routes::metrics::get_cluster_metrics))

        // Console routes (WebSocket)
        .route("/vms/:id/console", get(routes::console::console_handler))

        // Auth routes
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/refresh", post(routes::auth::refresh_token))

        // AI routes - Revolutionary intelligent features
        .nest("/ai", routes::ai::ai_routes())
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
    // TODO: Check Kubernetes connectivity
    // TODO: Check database connectivity
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "ready",
        })),
    )
}
