// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Postgres round trip through the queries the server runs. Needs an empty
//! database:
//! `POSTGRES_TEST_URL=postgres://user:pass@localhost/ragnarok_test cargo test --test postgres_smoke -- --ignored`

use ragnarok::db::connect_and_migrate;
use ragnarok::services::audit_service::{AuditEntry, AuditService};
use ragnarok::services::auth_service::AuthService;
use ragnarok::services::settings_service::{SettingsService, UpdateSecuritySettingsRequest};

#[tokio::test]
#[ignore = "requires POSTGRES_TEST_URL and a running PostgreSQL instance"]
async fn postgres_auth_settings_and_audit_roundtrip() {
    let url = std::env::var("POSTGRES_TEST_URL").expect("Set POSTGRES_TEST_URL to run this test");
    let db = connect_and_migrate(&url)
        .await
        .expect("postgres connect and migrate");

    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe {
        std::env::set_var(
            "RAGNAROK_ADMIN_PASSWORD_HASH",
            bcrypt::hash("correct horse", 4).unwrap(),
        )
    };
    let auth = AuthService::new("secret".into(), 3600, db.clone());
    auth.load_users_from_env().await.expect("seed admin");
    let login = auth
        .authenticate("admin", "correct horse", None, "127.0.0.1", "test")
        .await
        .expect("login");
    assert_eq!(login.user.username, "admin");

    auth.set_mfa_secret("admin", "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP", true)
        .await
        .expect("set mfa");
    assert!(auth.mfa_enabled_for_user("admin").await.unwrap());
    let codes = auth.generate_backup_codes("admin").await.expect("codes");
    assert!(auth.verify_mfa_code("admin", &codes[0]).await.unwrap());
    assert!(!auth.verify_mfa_code("admin", &codes[0]).await.unwrap());
    auth.disable_mfa("admin").await.expect("disable mfa");

    SettingsService::update_security_settings(
        &db,
        UpdateSecuritySettingsRequest {
            require_mfa: Some(true),
        },
    )
    .await
    .expect("settings");
    assert!(SettingsService::require_mfa_enabled(&db).await.unwrap());

    let audit = AuditService::new(db);
    audit
        .log(AuditEntry {
            id: "pg-1".to_string(),
            timestamp: chrono::Utc::now(),
            username: "admin".to_string(),
            role: "Admin".to_string(),
            action: "test".to_string(),
            resource_type: "pod".to_string(),
            resource_id: "default/demo".to_string(),
            method: "GET".to_string(),
            path: "/test".to_string(),
            status_code: 200,
            request_id: None,
            duration_ms: None,
        })
        .await;
    let (entries, total) = audit.get_entries(10, 0).await;
    assert_eq!(total, 1);
    assert_eq!(entries[0].id, "pg-1");
}
