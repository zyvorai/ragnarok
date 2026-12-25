// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! HTTP router.

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method, StatusCode},
    middleware as axum_mw,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};

use crate::config::Config;
use crate::{middleware, routes, AppState};

fn cors_layer(config: &Config) -> CorsLayer {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    if config.cors_origins.iter().any(|o| o == "*") {
        tracing::warn!("CORS: Using wildcard origin '*' (development only)");
        cors.allow_origin(tower_http::cors::Any)
            .allow_credentials(false)
    } else {
        let origins: Vec<HeaderValue> = config
            .cors_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        cors.allow_origin(origins)
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        // Health check & metrics (unauthenticated)
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .route("/metrics", get(middleware::prometheus::metrics_handler))
        .nest("/api/v1", api_v1_routes(state.clone()))
        .layer(axum_mw::from_fn(middleware::prometheus::track_metrics))
        .layer(axum_mw::from_fn(middleware::request_id))
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(cors_layer(&state.config))
        .layer(DefaultBodyLimit::max(1024 * 1024)) // 1MB
        .with_state(state)
}

fn api_v1_routes(state: AppState) -> Router<AppState> {
    let admin = Router::new()
        .route(
            "/users",
            get(routes::users::list_users).post(routes::users::create_user),
        )
        .route(
            "/users/{id}",
            get(routes::users::get_user)
                .put(routes::users::update_user)
                .delete(routes::users::delete_user),
        )
        .route(
            "/rbac/custom-roles",
            get(routes::custom_roles::list_custom_roles)
                .post(routes::custom_roles::create_custom_role),
        )
        .route(
            "/rbac/custom-roles/{id}",
            get(routes::custom_roles::get_custom_role)
                .put(routes::custom_roles::update_custom_role)
                .delete(routes::custom_roles::delete_custom_role),
        )
        .route("/settings/ldap", get(routes::settings::get_ldap_settings))
        .route(
            "/settings/ldap",
            put(routes::settings::update_ldap_settings),
        )
        .route(
            "/settings/ldap/test",
            post(routes::settings::test_ldap_settings),
        )
        .route(
            "/settings/security",
            get(routes::settings::get_security_settings),
        )
        .route(
            "/settings/security",
            put(routes::settings::update_security_settings),
        )
        .route_layer(axum_mw::from_fn(middleware::require_admin));

    // Each Kata handler checks its own permission.
    let kata = Router::new()
        .route("/kata/inventory", get(routes::kata::get_inventory))
        .route("/kata/templates", get(routes::kata::get_templates))
        .route(
            "/kata/pools",
            get(routes::kata::list_pools).post(routes::kata::create_pool),
        )
        .route("/kata/pools/{name}", delete(routes::kata::delete_pool))
        .route(
            "/kata/workloads",
            get(routes::kata::list_workloads).post(routes::kata::create_workload),
        )
        .route(
            "/kata/workloads/{namespace}/{name}",
            delete(routes::kata::delete_workload),
        )
        .route("/kata/digest-check", post(routes::kata::check_digest));

    let account = Router::new()
        .route("/auth/permissions", get(routes::auth::my_permissions))
        .route("/auth/sessions", get(routes::sessions::list_sessions))
        .route(
            "/auth/sessions/revoke",
            post(routes::sessions::revoke_session),
        )
        .route(
            "/auth/sessions/user/{username}",
            get(routes::sessions::list_user_sessions),
        )
        .route("/auth/mfa/status", get(routes::mfa::mfa_status))
        .route("/auth/mfa/setup", post(routes::mfa::mfa_setup))
        .route("/auth/mfa/confirm", post(routes::mfa::mfa_confirm))
        .route("/auth/mfa/disable", post(routes::mfa::mfa_disable))
        .route(
            "/auth/mfa/backup-codes",
            post(routes::mfa::mfa_backup_codes_generate),
        )
        .route("/audit", get(routes::audit::get_audit_log))
        .route("/namespaces", get(routes::namespaces::list_namespaces))
        .route("/rbac/matrix", get(routes::rbac::permission_matrix));

    // Order matters: require_auth is outermost, so an unauthenticated caller gets
    // 401 rather than a 402 about the licence.
    let protected = Router::new()
        .merge(admin)
        .merge(kata)
        .merge(account)
        .route_layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::audit::audit_log,
        ))
        .route_layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::require_active_license,
        ))
        .route_layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::require_auth,
        ));

    let public = Router::new()
        .route("/license/status", get(routes::license::get_license_status))
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/refresh", post(routes::auth::refresh_token))
        .route("/auth/config", get(routes::auth::auth_config))
        .route("/auth/oidc/callback", get(routes::oidc::oidc_callback))
        .route("/auth/oidc/token", post(routes::oidc::oidc_token))
        .route("/auth/oidc/discovery", get(routes::oidc::oidc_discovery));

    Router::new()
        .merge(protected)
        .merge(public)
        .route_layer(axum_mw::from_fn_with_state(
            state,
            middleware::global_rate_limit,
        ))
}

pub async fn health_check() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "healthy",
            "version": env!("CARGO_PKG_VERSION"),
        })),
    )
}

pub async fn readiness_check(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> (StatusCode, Json<serde_json::Value>) {
    use serde_json::json;

    let mut checks = json!({
        "status": "ready",
        "checks": {}
    });

    // Check Kubernetes connectivity (bounded so readiness probe cannot hang)
    match tokio::time::timeout(std::time::Duration::from_secs(8), state.kube.client()).await {
        Ok(Ok(_)) => {
            checks["checks"]["kubernetes"] = json!({
                "status": "ok",
                "message": "Kubernetes client configured"
            });
        }
        _ => {
            tracing::warn!("Readiness check: Kubernetes client unavailable or timed out");
            checks["checks"]["kubernetes"] = json!({
                "status": "error",
                "message": "Kubernetes connectivity check failed or timed out"
            });
            checks["status"] = json!("degraded");
        }
    }

    // Check database connectivity
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => {
            checks["checks"]["database"] = json!({
                "status": "ok",
                "message": "Database connected"
            });
        }
        Err(e) => {
            tracing::warn!("Readiness check: Database unavailable: {}", e);
            checks["checks"]["database"] = json!({
                "status": "error",
                "message": "Database connectivity check failed"
            });
            checks["status"] = json!("degraded");
        }
    }

    let status_code = if checks["status"] == "ready" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (status_code, Json(checks))
}
