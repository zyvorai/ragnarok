// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// GuestKit agent registration, secret issuance, heartbeat/report, and the
/// remediation action-request state machine (in-memory SQLite).
use ragnarok::config::Config;
use ragnarok::db::{connect_and_migrate, DbPool};
use ragnarok::services::guestkit_agent_service::GuestkitAgentService;
use std::env;
use std::sync::Mutex;

// check_bootstrap_token reads env vars via Config::from_env(); serialize those tests.
static ENV_LOCK: Mutex<()> = Mutex::new(());

async fn setup() -> DbPool {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("ragnarok.db");
    let url = format!("sqlite:{}?mode=rwc", db_path.display());
    let pool = connect_and_migrate(&url).await.expect("migrate");
    std::mem::forget(dir);
    pool
}

fn base_env() {
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-for-guestkit-test");
    env::remove_var("DATABASE_URL");
    env::remove_var("PORT");
}

fn clear_env() {
    env::remove_var("ENVIRONMENT");
    env::remove_var("JWT_SECRET");
    env::remove_var("RAGNAROK_GUESTKIT_BOOTSTRAP_TOKEN");
}

#[test]
fn check_bootstrap_token_open_when_unconfigured() {
    let _lock = ENV_LOCK.lock().unwrap();
    base_env();
    env::remove_var("RAGNAROK_GUESTKIT_BOOTSTRAP_TOKEN");
    let config = Config::from_env().expect("config");
    assert!(GuestkitAgentService::check_bootstrap_token(&config, None).is_ok());
    assert!(GuestkitAgentService::check_bootstrap_token(&config, Some("anything")).is_ok());
    clear_env();
}

#[test]
fn check_bootstrap_token_rejects_mismatch_when_configured() {
    let _lock = ENV_LOCK.lock().unwrap();
    base_env();
    env::set_var("RAGNAROK_GUESTKIT_BOOTSTRAP_TOKEN", "expected-token");
    let config = Config::from_env().expect("config");
    assert!(GuestkitAgentService::check_bootstrap_token(&config, Some("expected-token")).is_ok());
    assert!(GuestkitAgentService::check_bootstrap_token(&config, Some("wrong")).is_err());
    assert!(GuestkitAgentService::check_bootstrap_token(&config, None).is_err());
    clear_env();
}

#[tokio::test]
async fn register_issues_a_secret_and_reregistration_reuses_it() {
    let db = setup().await;
    let svc = GuestkitAgentService::new(db.clone());

    let first = svc
        .register("vm-host-1", "1.0.0", Some("default"), Some("vm-a"))
        .await
        .unwrap();
    assert!(!first.agent_secret.is_empty());

    let second = svc
        .register("vm-host-1", "1.0.1", Some("default"), Some("vm-a"))
        .await
        .unwrap();
    assert_eq!(first.agent_id, second.agent_id, "re-registration must reuse agent_id");
    assert_eq!(
        first.agent_secret, second.agent_secret,
        "re-registration must reuse the existing secret, not mint a new one"
    );
}

#[tokio::test]
async fn verify_agent_secret_accepts_correct_and_rejects_wrong_or_missing() {
    let db = setup().await;
    let svc = GuestkitAgentService::new(db.clone());
    let reg = svc
        .register("vm-host-2", "1.0.0", Some("default"), Some("vm-b"))
        .await
        .unwrap();

    assert!(svc
        .verify_agent_secret(&reg.agent_id, Some(&reg.agent_secret))
        .await
        .unwrap());
    assert!(!svc
        .verify_agent_secret(&reg.agent_id, Some("wrong-secret"))
        .await
        .unwrap());
    assert!(!svc.verify_agent_secret(&reg.agent_id, None).await.unwrap());
    assert!(!svc
        .verify_agent_secret("unknown-agent-id", Some(&reg.agent_secret))
        .await
        .unwrap());
}

#[tokio::test]
async fn pre_secret_agent_row_is_rejected_until_it_regenerates_one() {
    // Simulate an agent registered before this migration: row exists with a NULL
    // agent_secret. verify_agent_secret must reject it outright (secure by default).
    let db = setup().await;
    sqlx::query(
        "INSERT INTO guestkit_agents (id, namespace, vm_name, hostname, agent_version, registered_at, last_seen_at)
         VALUES ('legacy-agent', 'default', 'vm-legacy', 'legacy-host', '0.9.0', datetime('now'), datetime('now'))",
    )
    .execute(&db)
    .await
    .unwrap();

    let svc = GuestkitAgentService::new(db.clone());
    assert!(!svc
        .verify_agent_secret("legacy-agent", Some("anything"))
        .await
        .unwrap());

    // Re-registering the same (namespace, vm_name) picks up a freshly generated secret.
    let reg = svc
        .register("legacy-host", "1.0.0", Some("default"), Some("vm-legacy"))
        .await
        .unwrap();
    assert_eq!(reg.agent_id, "legacy-agent");
    assert!(!reg.agent_secret.is_empty());
    assert!(svc
        .verify_agent_secret("legacy-agent", Some(&reg.agent_secret))
        .await
        .unwrap());
}

#[tokio::test]
async fn heartbeat_and_report_update_last_seen() {
    let db = setup().await;
    let svc = GuestkitAgentService::new(db.clone());
    let reg = svc
        .register("vm-host-3", "1.0.0", Some("default"), Some("vm-c"))
        .await
        .unwrap();

    svc.store_heartbeat(&reg.agent_id, &serde_json::json!({"heartbeat": {"agent_state": "ok"}}))
        .await
        .unwrap();
    svc.store_report(&reg.agent_id, &serde_json::json!({"guest_health": {"score": 100}}))
        .await
        .unwrap();

    let state = svc.get_state("default", "vm-c").await.unwrap().unwrap();
    assert!(state.heartbeat.is_some());
    assert!(state.report.is_some());
    assert!(state.last_seen_at.is_some());
}

#[tokio::test]
async fn action_request_lifecycle_approve_and_reject() {
    let db = setup().await;
    let svc = GuestkitAgentService::new(db.clone());
    let reg = svc
        .register("vm-host-4", "1.0.0", Some("default"), Some("vm-d"))
        .await
        .unwrap();

    let pending = svc
        .create_action_request(
            &reg.agent_id,
            "restart_unit",
            &serde_json::json!({"unit_name": "nginx.service"}),
            "admin",
            true,
        )
        .await
        .unwrap();
    assert_eq!(pending.status, "pending");

    svc.decide_action_request(&pending.id, true, "admin").await.unwrap();
    let dispatchable = svc.get_action_request(&pending.id).await.unwrap().unwrap();
    assert_eq!(dispatchable.status, "approved");

    svc.mark_action_result(&pending.id, "completed", &serde_json::json!({"ok": true}))
        .await
        .unwrap();

    let auto_approved = svc
        .create_action_request(
            &reg.agent_id,
            "collect_support_bundle",
            &serde_json::json!({}),
            "admin",
            false,
        )
        .await
        .unwrap();
    assert_eq!(auto_approved.status, "approved");

    svc.decide_action_request(&auto_approved.id, false, "admin")
        .await
        .expect_err("already-approved request should not be decidable again");

    let audit = svc.list_action_audit(10).await.unwrap();
    assert_eq!(audit.len(), 2);
}
