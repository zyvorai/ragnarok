// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method, StatusCode},
    middleware as axum_mw,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use ragnarok::{config, db, error, kube, middleware, routes, services, AppState};

use config::Config;
use error::Result;
use services::{
    cluster_manager::ClusterManager, AuditService, AuthService, ConsoleService, EventService,
    ExposureService, MetricsService, MigrationService, NetworkService, PluginService,
    SecurityGroupService, StorageService, TemplateService, TopologyService, VmService,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // Install Rustls crypto provider before anything uses TLS (kube, sqlx, axum-server)
    rustls::crypto::ring::default_provider()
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
    if let Err(e) = ragnarok::zeus::ZeusOrchestrator::bootstrap(&db, &config).await {
        tracing::warn!("Zeus provider bootstrap skipped: {}", e);
    }

    // Initialize services
    tracing::info!("Initializing cluster manager and core services...");
    let cluster_manager = Arc::new(ClusterManager::new(db.clone(), &config));
    let vm_service = VmService::new(
        cluster_manager.clone(),
        config.vm_initial_password.clone(),
        config.guestkit_agent_base_url.clone(),
        config.guestkit_bootstrap_token.clone(),
    );
    let network_service = NetworkService::new(cluster_manager.clone());
    let storage_service = StorageService::new(cluster_manager.clone());
    let metrics_service = MetricsService::new(config.prometheus_url.clone());
    tracing::info!("Initializing auth service...");
    let auth_service = AuthService::new(config.jwt_secret.clone(), config.token_expiry, db.clone());
    auth_service.load_users_from_env().await?;
    tracing::info!("Initializing platform services...");
    let console_service = ConsoleService::new(cluster_manager.clone());
    let event_service = EventService::new(cluster_manager.clone());
    let migration_service = MigrationService::new(cluster_manager.clone());
    let topology_service = TopologyService::new(cluster_manager.clone());
    let plugin_service = PluginService::new(db.clone());
    plugin_service.init_builtin_plugins().await;
    let (event_tx, _) = tokio::sync::broadcast::channel::<ragnarok::SseEvent>(256);
    let audit_service = AuditService::new(db.clone()).with_event_tx(event_tx.clone());
    let template_service = TemplateService::new(db.clone());
    let security_group_service = SecurityGroupService::new(db.clone());
    let exposure_service = ExposureService::new(db.clone(), cluster_manager.clone());
    let ai_state = routes::ai::AiState::new(&config);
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
        audit_service: Arc::new(audit_service),
        template_service: Arc::new(template_service),
        security_group_service: Arc::new(security_group_service),
        exposure_service: Arc::new(exposure_service),
        cluster_manager: cluster_manager.clone(),
        ai_state,
        config: config.clone(),
        login_rate_limiter: routes::auth::LoginRateLimiter::default(),
        global_rate_limiter: middleware::rate_limit::GlobalRateLimiter::new(
            config.rate_limit_per_minute,
            60,
        ),
        db: db.clone(),
        event_tx: event_tx.clone(),
    };

    let scheduler_state = app_state.clone();
    tokio::spawn(async move {
        let leader =
            services::leader_election::LeaderElector::new("ragnarok-snapshot-scheduler").await;
        services::snapshot_scheduler::run_snapshot_scheduler(scheduler_state, leader).await;
    });

    let notify_state = app_state.clone();
    tokio::spawn(async move {
        services::notification_worker::run_notification_worker(notify_state).await;
    });

    let backup_sync_state = app_state.clone();
    tokio::spawn(async move {
        let leader = services::leader_election::LeaderElector::new("ragnarok-backup-sync").await;
        services::backup_policy_sync_service::run_backup_policy_sync_worker(
            backup_sync_state,
            leader,
        )
        .await;
    });

    let baseline_state = app_state.clone();
    tokio::spawn(async move {
        let leader =
            services::leader_election::LeaderElector::new("ragnarok-baseline-worker").await;
        ragnarok::intelligence::baseline_worker::run_baseline_worker(baseline_state, leader).await;
    });

    let grpc_state = app_state.clone();
    tokio::spawn(async move {
        if let Err(e) = ragnarok::grpc::run_grpc_server(grpc_state).await {
            tracing::error!("gRPC server exited: {e}");
        }
    });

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
                header::HeaderName::from_static("x-cluster-id"),
            ]);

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
        // Health check & metrics (unauthenticated)
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .route("/metrics", get(middleware::prometheus::metrics_handler))
        // API v1 routes
        .nest("/api/v1", api_v1_routes(app_state.clone()))
        // Apply middleware
        .layer(axum_mw::from_fn(middleware::prometheus::track_metrics))
        .layer(axum_mw::from_fn(middleware::request_id))
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(DefaultBodyLimit::max(1024 * 1024)) // 1MB
        .with_state(app_state.clone());

    spawn_scheduler_webhook_listener(&config, app_state.clone());
    spawn_guestkit_mtls_listener(&config, app_state.clone());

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

fn api_v1_routes(app_state: AppState) -> Router<AppState> {
    // AI routes - split into read and write
    let (ai_read_routes, ai_write_routes) = routes::ai::ai_routes();

    // Admin-only routes - destructive operations requiring Admin role
    let admin_routes = Router::new()
        .route("/vms/{id}", delete(routes::vms::delete_vm))
        .route("/plugins/{id}", delete(routes::plugins::unregister_plugin))
        .route(
            "/templates/{id}",
            delete(routes::templates::delete_template),
        )
        .route("/users", get(routes::users::list_users))
        .route("/users", post(routes::users::create_user))
        .route("/users/{id}", get(routes::users::get_user))
        .route(
            "/users/{id}",
            axum::routing::put(routes::users::update_user),
        )
        .route("/users/{id}", delete(routes::users::delete_user))
        .route(
            "/rbac/custom-roles",
            get(routes::custom_roles::list_custom_roles),
        )
        .route(
            "/rbac/custom-roles",
            post(routes::custom_roles::create_custom_role),
        )
        .route(
            "/rbac/custom-roles/{id}",
            get(routes::custom_roles::get_custom_role),
        )
        .route(
            "/rbac/custom-roles/{id}",
            axum::routing::put(routes::custom_roles::update_custom_role),
        )
        .route(
            "/rbac/custom-roles/{id}",
            delete(routes::custom_roles::delete_custom_role),
        )
        .route("/quotas", get(routes::quotas::list_quotas))
        .route("/quotas", post(routes::quotas::create_quota))
        .route("/quotas/{id}", delete(routes::quotas::delete_quota))
        .route(
            "/governance/trust-domains",
            get(routes::governance::list_trust_domains_route),
        )
        .route(
            "/governance/trust-domains",
            post(routes::governance::create_trust_domain_route),
        )
        .route(
            "/governance/trust-domains/{id}",
            delete(routes::governance::delete_trust_domain_route),
        )
        .route(
            "/governance/confidential-audit",
            get(routes::governance::list_confidential_audit),
        )
        .route(
            "/governance/confidential-audit/export",
            get(routes::governance::export_confidential_audit),
        )
        .route(
            "/notifications/channels",
            post(routes::notifications::create_channel),
        )
        .route(
            "/notifications/channels/{id}/test",
            post(routes::notifications::test_channel),
        )
        .route(
            "/notifications/channels/{id}",
            delete(routes::notifications::delete_channel),
        )
        .route("/clusters", post(routes::clusters::register_cluster))
        .route("/clusters/{id}", delete(routes::clusters::delete_cluster))
        .route(
            "/backups/policies/{id}",
            delete(routes::backups::delete_backup_policy),
        )
        .route(
            "/backups/policies/{id}",
            put(routes::backups::update_backup_policy),
        )
        .route(
            "/gitops/repositories/{id}",
            delete(routes::gitops::delete_gitops_repository),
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
        .route(
            "/backups/policies/sync-velero",
            post(routes::backups::sync_velero_schedules),
        )
        .route_layer(axum_mw::from_fn(middleware::require_admin));

    // Write routes - require Admin or Developer role
    let write_routes = Router::new()
        .route("/vms", post(routes::vms::create_vm))
        .route("/vms/bulk", post(routes::bulk::bulk_vm_action))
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
        .route("/vms/{id}/migrate", post(routes::migrations::migrate_vm))
        .route("/vms/{id}/baseline", post(routes::vms::set_vm_baseline))
        .route("/vms/{id}/restore", post(routes::vms::restore_vm))
        .route(
            "/vms/{id}/attestation",
            post(routes::vms::submit_vm_attestation),
        )
        .route(
            "/migrations/{id}",
            delete(routes::migrations::cancel_migration),
        )
        .route(
            "/guestkit/agents/{agent_id}/actions/restart-unit",
            post(routes::guestkit_agent::request_restart_unit),
        )
        .route(
            "/guestkit/agents/{agent_id}/actions/support-bundle",
            post(routes::guestkit_agent::request_support_bundle),
        )
        .route(
            "/guestkit/actions/{id}/approve",
            post(routes::guestkit_agent::approve_action),
        )
        .route(
            "/guestkit/actions/{id}/reject",
            post(routes::guestkit_agent::reject_action),
        )
        .route("/plugins", post(routes::plugins::register_plugin))
        .route("/plugins/{id}/toggle", post(routes::plugins::toggle_plugin))
        .route("/templates", post(routes::templates::create_template))
        .route(
            "/vms/{id}/as-template",
            post(routes::templates::create_template_from_vm),
        )
        .route(
            "/backups/policies",
            post(routes::backups::create_backup_policy),
        )
        .route(
            "/backups/velero/restore",
            post(routes::backups::restore_velero_backup),
        )
        .route(
            "/gitops/repositories",
            post(routes::gitops::create_gitops_repository),
        )
        .route(
            "/gitops/repositories/{id}/reconcile",
            post(routes::gitops::reconcile_gitops_repository),
        )
        .route(
            "/snapshot-schedules",
            post(routes::snapshot_schedules::create_snapshot_schedule),
        )
        .route(
            "/snapshot-schedules/{id}",
            delete(routes::snapshot_schedules::delete_snapshot_schedule),
        )
        .route("/ssh-keys", post(routes::ssh_keys::create_ssh_key))
        .route("/vms/import", post(routes::import::import_vm))
        .route(
            "/ssh-keys/{key_id}",
            delete(routes::ssh_keys::delete_ssh_key),
        )
        .route(
            "/vms/{id}/hardware/cpu",
            axum::routing::put(routes::hardware::set_cpu),
        )
        .route(
            "/vms/{id}/hardware/memory",
            axum::routing::put(routes::hardware::set_memory),
        )
        .route(
            "/vms/{id}/hardware/interfaces",
            post(routes::hardware::add_interface),
        )
        .route(
            "/vms/{id}/hardware/interfaces/{iface_name}",
            delete(routes::hardware::remove_interface),
        )
        .route("/vms/{id}/disks", post(routes::hotplug::add_disk))
        .route(
            "/vms/{id}/disks/{disk_name}",
            delete(routes::hotplug::remove_disk),
        )
        .route(
            "/network-policies/dry-run",
            post(routes::network_policies::dry_run_create_network_policy),
        )
        .route(
            "/network-policies/simulate",
            post(routes::network_policies::simulate_network_policy),
        )
        .route(
            "/network-policies",
            post(routes::network_policies::create_network_policy),
        )
        .route(
            "/network-policies/{name}",
            put(routes::network_policies::replace_network_policy)
                .patch(routes::network_policies::patch_network_policy)
                .delete(routes::network_policies::delete_network_policy),
        )
        .route(
            "/cilium-network-policies",
            post(routes::network_policies::create_cilium_network_policy),
        )
        .route(
            "/cilium-network-policies/{name}",
            put(routes::network_policies::replace_cilium_network_policy)
                .delete(routes::network_policies::delete_cilium_network_policy),
        )
        .route(
            "/security-groups",
            post(routes::security_groups::create_security_group),
        )
        .route(
            "/security-groups/{id}",
            put(routes::security_groups::replace_security_group)
                .delete(routes::security_groups::delete_security_group),
        )
        .route(
            "/security-groups/{id}/rules",
            post(routes::security_groups::add_rule),
        )
        .route(
            "/security-groups/{id}/rules/{rule_id}",
            delete(routes::security_groups::delete_rule),
        )
        .route(
            "/vms/{id}/security-groups",
            post(routes::security_groups::attach_security_group),
        )
        .route(
            "/vms/{id}/security-groups/{sg_id}",
            delete(routes::security_groups::detach_security_group),
        )
        .route(
            "/vms/{id}/exposure",
            put(routes::security_groups::put_vm_exposure)
                .delete(routes::security_groups::delete_vm_exposure),
        )
        .nest("/ai", ai_write_routes)
        .route(
            "/confidential/attestation/verify",
            post(routes::confidential::post_attestation_verify),
        )
        .route(
            "/confidential/secrets/release",
            post(routes::confidential::post_secret_release),
        )
        .route(
            "/confidential/secrets/{vm_id}/status",
            get(routes::confidential::get_secret_status),
        )
        .route(
            "/confidential/guestkit/inspect",
            post(routes::confidential::post_guestkit_inspect),
        )
        .route(
            "/confidential/preflight",
            post(routes::confidential::post_preflight),
        )
        .route(
            "/confidential/trust/evaluate",
            post(routes::confidential::post_trust_evaluate),
        )
        .route(
            "/confidential/trust/enforce",
            post(routes::confidential::post_trust_enforce),
        )
        .route(
            "/confidential/images/sign",
            post(routes::confidential::post_image_sign),
        )
        .route(
            "/confidential/security-profiles/resolve",
            post(routes::confidential::post_resolve_security_profile),
        )
        .route(
            "/confidential/scheduler/admit",
            post(routes::confidential::post_scheduler_admit),
        )
        .route_layer(axum_mw::from_fn_with_state(
            app_state.clone(),
            middleware::quota::check_quota,
        ))
        .route_layer(axum_mw::from_fn(middleware::require_write_access));

    // Read routes - any authenticated user
    let read_routes = Router::new()
        .route("/vms", get(routes::vms::list_vms))
        .route("/vms/{id}", get(routes::vms::get_vm))
        .route("/networks", get(routes::networks::list_networks))
        .route("/storage/volumes", get(routes::storage::list_volumes))
        .route(
            "/storage/class-recommendations",
            get(routes::storage::storage_class_recommendations),
        )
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
        .route("/migrations/{id}", get(routes::migrations::get_migration))
        .route("/vms/{id}/security", get(routes::vms::get_vm_security))
        .route("/security/report", get(routes::vms::get_cluster_security))
        .route(
            "/security/compliance-export",
            get(routes::vms::get_cluster_security),
        )
        .route("/vms/{id}/snapshots", get(routes::vms::list_vm_snapshots))
        .route("/vms/{id}/yaml", get(routes::vms::get_vm_yaml))
        .route("/vms/{id}/pod", get(routes::vms::get_vm_pod))
        .route(
            "/metrics/capacity",
            get(routes::metrics::get_capacity_forecast),
        )
        .route("/incidents", get(routes::metrics::get_incidents))
        .route("/vms/{id}/guest", get(routes::vms::get_vm_guest_info))
        .route(
            "/vms/{id}/guestkit",
            get(routes::guestkit_agent::get_agent_state),
        )
        .route(
            "/guestkit/actions/audit",
            get(routes::guestkit_agent::list_action_audit),
        )
        .route(
            "/vms/{id}/network-debug",
            get(routes::vms::get_vm_network_debug),
        )
        .route(
            "/vms/{id}/storage-intelligence",
            get(routes::vms::get_vm_storage_intelligence),
        )
        .route("/vms/{id}/events", get(routes::vms::get_vm_events))
        .route("/vms/{id}/hardware", get(routes::hardware::get_hardware))
        .route("/plugins", get(routes::plugins::list_plugins))
        .route("/plugins/{id}", get(routes::plugins::get_plugin))
        .route("/audit", get(routes::audit::get_audit_log))
        .route("/events/stream", get(routes::events::sse_stream))
        .route("/templates", get(routes::templates::list_templates))
        .route("/ssh-keys", get(routes::ssh_keys::list_ssh_keys))
        .route(
            "/notifications/channels",
            get(routes::notifications::list_channels),
        )
        .route("/templates/{id}", get(routes::templates::get_template))
        .route("/clusters", get(routes::clusters::list_clusters))
        .route("/clusters/{id}", get(routes::clusters::get_cluster))
        .route(
            "/clusters/{id}/health",
            get(routes::clusters::cluster_health),
        )
        .route(
            "/backups/policies",
            get(routes::backups::list_backup_policies),
        )
        .route(
            "/backups/policies/{id}/manifest-hint",
            get(routes::backups::backup_policy_manifest_hint),
        )
        .route(
            "/backups/policies/{id}",
            get(routes::backups::get_backup_policy),
        )
        .route(
            "/gitops/repositories",
            get(routes::gitops::list_gitops_repositories),
        )
        .route(
            "/gitops/repositories/{id}",
            get(routes::gitops::get_gitops_repository),
        )
        .route(
            "/gitops/repositories/{id}/sync-status",
            post(routes::gitops::refresh_gitops_sync_status),
        )
        .route(
            "/gitops/repositories/{id}/sync-log",
            get(routes::gitops::list_gitops_sync_log),
        )
        .route(
            "/gitops/repositories/{id}/manifests",
            get(routes::gitops::list_gitops_manifests),
        )
        .route(
            "/gitops/repositories/{id}/drift",
            get(routes::gitops::gitops_drift_report),
        )
        .route(
            "/gitops/repositories/{id}/vm-reconcile-log",
            get(routes::gitops::list_gitops_vm_reconcile_log),
        )
        .route(
            "/snapshot-schedules",
            get(routes::snapshot_schedules::list_snapshot_schedules),
        )
        .route("/backups/velero", get(routes::backups::list_velero_backups))
        .route(
            "/backups/velero/restores",
            get(routes::backups::list_velero_restores),
        )
        .route("/backups/dr/status", get(routes::ecosystem::get_dr_status))
        .route(
            "/backups/policies/{id}/trigger",
            post(routes::backups::trigger_backup_policy),
        )
        .route(
            "/network-policies",
            get(routes::network_policies::list_network_policies),
        )
        .route(
            "/network-policies/{name}",
            get(routes::network_policies::get_network_policy),
        )
        .route(
            "/network-observability/aggregates",
            get(routes::network_observability::network_observability_aggregates),
        )
        .route("/ipam/vmi-ips", get(routes::ipam::list_vmi_ip_allocations))
        .route(
            "/ipam/service-ips",
            get(routes::ipam::list_service_cluster_ips),
        )
        .route(
            "/ipam/metallb-pools",
            get(routes::ipam::list_metallb_ip_pools),
        )
        .route(
            "/cilium-network-policies",
            get(routes::network_policies::list_cilium_network_policies),
        )
        .route(
            "/cilium-network-policies/{name}",
            get(routes::network_policies::get_cilium_network_policy),
        )
        .route(
            "/security-groups/capabilities",
            get(routes::security_groups::get_capabilities),
        )
        .route(
            "/security-groups",
            get(routes::security_groups::list_security_groups),
        )
        .route(
            "/security-groups/{id}",
            get(routes::security_groups::get_security_group),
        )
        .route(
            "/vms/{id}/security-groups",
            get(routes::security_groups::list_vm_security_groups),
        )
        .route(
            "/vms/{id}/exposure",
            get(routes::security_groups::get_vm_exposure),
        )
        .route(
            "/observability/overview",
            get(routes::observability::observability_overview),
        )
        .route(
            "/observability/dashboards",
            get(routes::dashboards::list_dashboards),
        )
        .route(
            "/observability/dashboards/{id}",
            get(routes::dashboards::get_dashboard),
        )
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
        .route("/namespaces", get(routes::namespaces::list_namespaces))
        .route("/rbac/matrix", get(routes::rbac::permission_matrix))
        .nest("/ai", ai_read_routes)
        .nest("/intelligence", routes::intelligence::intelligence_routes())
        .nest("/zeus", ragnarok::zeus::zeus_routes())
        .nest("/platform", routes::ecosystem::ecosystem_routes())
        .route(
            "/confidential/capabilities",
            get(routes::confidential::get_capabilities),
        )
        .route(
            "/confidential/attestation/{vm_id}/status",
            get(routes::confidential::get_attestation_status),
        )
        .route(
            "/confidential/attestation/{vm_id}/explain",
            get(routes::confidential::get_attestation_explain),
        )
        .route(
            "/confidential/trust-score/{id}",
            get(routes::confidential::get_trust_score),
        )
        .route(
            "/confidential/trust-scores",
            get(routes::confidential::get_trust_scores_fleet),
        )
        .route(
            "/confidential/images",
            get(routes::confidential::get_image_catalog),
        )
        .route(
            "/confidential/sovereign/status",
            get(routes::confidential::get_sovereign_status),
        )
        .route(
            "/confidential/spire/status",
            get(routes::confidential::get_spire_status),
        )
        .route(
            "/confidential/trust/quarantine",
            get(routes::confidential::get_quarantine_list),
        )
        .route(
            "/confidential/runtime-pools",
            get(routes::confidential::get_runtime_pools)
                .post(routes::confidential::post_runtime_pool),
        )
        .route(
            "/confidential/runtime-pools/{name}",
            delete(routes::confidential::delete_runtime_pool),
        )
        .route(
            "/confidential/firmware-inventory",
            get(routes::confidential::get_firmware_inventory),
        )
        .route(
            "/confidential/kata/workloads",
            post(routes::confidential::post_kata_workload),
        )
        .route(
            "/confidential/kata/workloads",
            get(routes::confidential::list_kata_workloads),
        )
        .route(
            "/confidential/kata/workloads/{namespace}/{name}",
            delete(routes::confidential::delete_kata_workload),
        )
        .route(
            "/confidential/kata/catalog",
            get(routes::confidential::get_kata_catalog),
        )
        .route(
            "/confidential/kata/templates",
            get(routes::confidential::get_kata_templates),
        )
        .route(
            "/confidential/kata/init-data/validate",
            post(routes::confidential::post_kata_init_data_validate),
        )
        .route(
            "/confidential/kata/init-data/generate",
            post(routes::confidential::post_kata_init_data_generate),
        )
        .route(
            "/confidential/kata/inventory",
            get(routes::confidential::get_kata_inventory),
        )
        .route(
            "/confidential/kata/preflight",
            get(routes::confidential::get_kata_preflight),
        )
        .merge(ragnarok::confidential::kata_hotplug::kata_hotplug_routes())
        .merge(ragnarok::routes::fluxvm::fluxvm_routes())
        .route(
            "/confidential/gpu-quota-usage",
            get(routes::confidential::get_gpu_quota_usage),
        )
        .route(
            "/confidential/security-profiles",
            get(routes::confidential::get_security_profiles),
        )
        .route(
            "/confidential/fabric/readiness",
            get(routes::confidential::get_fabric_readiness),
        )
        .route(
            "/confidential/platform/summary",
            get(routes::confidential::get_platform_summary),
        )
        .route(
            "/confidential/hub/bundle",
            get(routes::confidential::get_confidential_hub_bundle),
        )
        .route(
            "/confidential/trust-policy/validate",
            post(routes::confidential::post_trust_policy_validate),
        );

    // Wrap mutation routes with audit logging
    let mutations = Router::new()
        .merge(admin_routes)
        .merge(write_routes)
        .route_layer(axum_mw::from_fn_with_state(
            app_state.clone(),
            middleware::audit::audit_log,
        ));

    // All protected routes require authentication, and -- once authenticated -- an
    // active license (or an unexpired keyless trial). require_active_license is layered
    // before require_auth here so require_auth ends up outermost and runs first: an
    // unauthenticated caller gets 401, not a 402 about trial state.
    let protected = Router::new()
        .merge(mutations)
        .merge(read_routes)
        .route_layer(axum_mw::from_fn_with_state(
            app_state.clone(),
            middleware::require_active_license,
        ))
        .route_layer(axum_mw::from_fn_with_state(
            app_state.clone(),
            middleware::require_auth,
        ));

    // Public routes - no authentication required
    let public = Router::new()
        .route("/license/status", get(routes::license::get_license_status))
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/refresh", post(routes::auth::refresh_token))
        .route("/auth/config", get(routes::auth::auth_config))
        .route("/auth/oidc/callback", get(routes::oidc::oidc_callback))
        .route("/auth/oidc/token", post(routes::oidc::oidc_token))
        .route("/auth/oidc/discovery", get(routes::oidc::oidc_discovery))
        .route(
            "/confidential/composite/status",
            get(routes::confidential::get_composite_status),
        )
        .route(
            "/confidential/scheduler/admit-webhook",
            post(routes::confidential::post_scheduler_admit_webhook),
        )
        // GuestKit agent push routes: paths are dictated by the shipped `zyvor-guest-agent`
        // binary -- see routes/guestkit_agent.rs. `register` checks a bootstrap token
        // in-body; `heartbeat`/`report` require an `X-Agent-Secret` header (issued at
        // register) matching the stored per-agent secret.
        .route(
            "/guest-agents/register",
            post(routes::guestkit_agent::register),
        )
        .route(
            "/guest-agents/bootstrap-info",
            get(routes::guestkit_agent::bootstrap_info),
        )
        .route(
            "/guest-agents/bootstrap",
            post(routes::guestkit_agent::bootstrap_cert),
        )
        .route(
            "/guest-agents/{agent_id}/heartbeat",
            post(routes::guestkit_agent::heartbeat),
        )
        .route(
            "/guest-agents/{agent_id}/report",
            post(routes::guestkit_agent::report),
        )
        .route(
            "/guestkit/agent-binary/{os}/{arch}",
            get(routes::guestkit_agent::agent_binary),
        );

    Router::new()
        .merge(protected)
        .merge(public)
        .route_layer(axum_mw::from_fn(
            middleware::cluster::inject_cluster_context,
        ))
        .route_layer(axum_mw::from_fn_with_state(
            app_state,
            middleware::global_rate_limit,
        ))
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

async fn readiness_check(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> (StatusCode, Json<serde_json::Value>) {
    use serde_json::json;

    let mut checks = json!({
        "status": "ready",
        "checks": {}
    });

    // Check Kubernetes connectivity (bounded so readiness probe cannot hang)
    match tokio::time::timeout(
        std::time::Duration::from_secs(8),
        crate::kube::create_client(),
    )
    .await
    {
        Ok(Ok(_client)) => {
            checks["checks"]["kubernetes"] = json!({
                "status": "ok",
                "message": "Connected to Kubernetes API"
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
                "message": "SQLite database connected"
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

/// Dedicated HTTPS listener for Kubernetes scheduler ValidatingWebhook (port 8443).
fn spawn_scheduler_webhook_listener(config: &Arc<Config>, state: AppState) {
    let (Some(cert_path), Some(key_path)) = (&config.webhook_tls_cert, &config.webhook_tls_key)
    else {
        return;
    };
    if !std::path::Path::new(cert_path).exists() || !std::path::Path::new(key_path).exists() {
        tracing::warn!(
            "RAGNAROK_WEBHOOK_TLS_* set but cert files missing — webhook TLS listener disabled"
        );
        return;
    }
    let port = config.webhook_tls_port;
    let cert = cert_path.clone();
    let key = key_path.clone();
    tokio::spawn(async move {
        let webhook_app = Router::new()
            .route(
                "/api/v1/confidential/scheduler/admit-webhook",
                post(routes::confidential::post_scheduler_admit_webhook),
            )
            .route_layer(axum_mw::from_fn(
                middleware::cluster::inject_cluster_context,
            ))
            .with_state(state);
        match build_tls_config_from_paths(&cert, &key).await {
            Ok(tls) => {
                let addr = SocketAddr::from(([0, 0, 0, 0], port));
                tracing::info!(
                    "Scheduler webhook TLS listening on https://{} (admit-webhook only)",
                    addr
                );
                if let Err(e) = axum_server::bind_rustls(addr, tls)
                    .serve(webhook_app.into_make_service())
                    .await
                {
                    tracing::error!("Webhook TLS server error: {}", e);
                }
            }
            Err(e) => tracing::error!("Webhook TLS config failed: {}", e),
        }
    });
}

/// Dedicated mTLS listener for GuestKit agents that upgraded past bootstrap-token auth: the
/// agent binary calls `/api/v1/guest-agents/bootstrap` automatically after register and, if it
/// succeeds, switches its heartbeat/report client to present the issued cert -- reachable only
/// here, not the plain-HTTP `/api/v1` router, since this listener REQUIRES a client cert
/// signed by our own CA. Agents that never bootstrap mTLS keep using the plain listener.
fn spawn_guestkit_mtls_listener(config: &Arc<Config>, state: AppState) {
    if !config.guestkit_mtls_enabled {
        return;
    }
    let config = config.clone();
    tokio::spawn(async move {
        let ca = services::guestkit_ca::GuestkitCa::new(config.guestkit_ca_dir.clone().into());
        let sans = vec![
            "ragnarok-backend".to_string(),
            "ragnarok-backend.ragnarok".to_string(),
            "ragnarok-backend.ragnarok.svc.cluster.local".to_string(),
            "localhost".to_string(),
        ];
        if let Err(e) = ca.ensure_server_tls(&sans) {
            tracing::error!("guestkit mTLS: failed to prepare server certificate: {}", e);
            return;
        }
        let (ca_pem, server_cert_pem, server_key_pem) = match (
            ca.ca_pem(),
            std::fs::read_to_string(ca.server_cert_path()),
            std::fs::read_to_string(ca.server_key_path()),
        ) {
            (Ok(a), Ok(b), Ok(c)) => (a, b, c),
            _ => {
                tracing::error!("guestkit mTLS: failed to read CA/server cert material");
                return;
            }
        };
        let server_config =
            match build_mtls_server_config(&ca_pem, &server_cert_pem, &server_key_pem) {
                Ok(c) => c,
                Err(e) => {
                    tracing::error!("guestkit mTLS: {}", e);
                    return;
                }
            };
        let mtls_app = Router::new()
            .route(
                "/api/v1/guest-agents/{agent_id}/heartbeat",
                post(routes::guestkit_agent::heartbeat),
            )
            .route(
                "/api/v1/guest-agents/{agent_id}/report",
                post(routes::guestkit_agent::report),
            )
            .with_state(state);
        let addr = SocketAddr::from(([0, 0, 0, 0], config.guestkit_mtls_port));
        tracing::info!(
            "GuestKit mTLS listening on https://{} (heartbeat/report only, client cert required)",
            addr
        );
        let tls_config =
            axum_server::tls_rustls::RustlsConfig::from_config(std::sync::Arc::new(server_config));
        if let Err(e) = axum_server::bind_rustls(addr, tls_config)
            .serve(mtls_app.into_make_service())
            .await
        {
            tracing::error!("GuestKit mTLS server error: {}", e);
        }
    });
}

/// Builds a `rustls::ServerConfig` that REQUIRES the client to present a cert signed by our
/// own CA -- the actual mutual-auth check the plain webhook TLS listener above doesn't do.
fn build_mtls_server_config(
    ca_pem: &str,
    server_cert_pem: &str,
    server_key_pem: &str,
) -> Result<rustls::ServerConfig> {
    use rustls::server::WebPkiClientVerifier;
    use rustls::RootCertStore;
    use rustls_pemfile::{certs, private_key};
    use std::io::BufReader;

    let ca_certs: Vec<_> = certs(&mut BufReader::new(ca_pem.as_bytes()))
        .collect::<std::result::Result<_, _>>()
        .map_err(|e| error::AppError::ConfigError(format!("parse CA cert: {e}")))?;
    let mut roots = RootCertStore::empty();
    for c in ca_certs {
        roots
            .add(c)
            .map_err(|e| error::AppError::ConfigError(format!("add CA to root store: {e}")))?;
    }
    let client_verifier = WebPkiClientVerifier::builder(std::sync::Arc::new(roots))
        .build()
        .map_err(|e| error::AppError::ConfigError(format!("build client verifier: {e}")))?;

    let server_certs: Vec<_> = certs(&mut BufReader::new(server_cert_pem.as_bytes()))
        .collect::<std::result::Result<_, _>>()
        .map_err(|e| error::AppError::ConfigError(format!("parse server cert: {e}")))?;
    let server_key = private_key(&mut BufReader::new(server_key_pem.as_bytes()))
        .map_err(|e| error::AppError::ConfigError(format!("parse server key: {e}")))?
        .ok_or_else(|| error::AppError::ConfigError("no private key found".to_string()))?;

    rustls::ServerConfig::builder()
        .with_client_cert_verifier(client_verifier)
        .with_single_cert(server_certs, server_key)
        .map_err(|e| error::AppError::ConfigError(format!("build TLS server config: {e}")))
}

async fn build_tls_config_from_paths(
    cert_path: &str,
    key_path: &str,
) -> Result<axum_server::tls_rustls::RustlsConfig> {
    use axum_server::tls_rustls::RustlsConfig;
    RustlsConfig::from_pem_file(cert_path, key_path)
        .await
        .map_err(|e| error::AppError::ConfigError(format!("Failed to load webhook TLS: {}", e)))
}

/// Build TLS config — uses provided cert/key files, or generates a self-signed cert.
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
        let key_pem = cert.key_pair.serialize_pem();

        let tls = RustlsConfig::from_pem(cert_pem.into_bytes(), key_pem.into_bytes())
            .await
            .map_err(|e| error::AppError::ConfigError(format!("Failed to configure TLS: {}", e)))?;

        tracing::warn!("Using self-signed TLS certificate (browsers will show a warning)");
        Ok(tls)
    }
}
