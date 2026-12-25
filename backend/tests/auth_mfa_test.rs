// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// MFA policy, backup codes, and security settings (in-memory SQLite).
use ragnarok::db::{DbPool, connect_and_migrate};
use ragnarok::services::auth_service::AuthService;
use ragnarok::services::settings_service::{SettingsService, UpdateSecuritySettingsRequest};

async fn setup() -> (DbPool, AuthService) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("ragnarok.db");
    let url = format!("sqlite:{}?mode=rwc", db_path.display());
    let pool = connect_and_migrate(&url).await.expect("migrate");
    std::mem::forget(dir);
    let auth = AuthService::new("test-jwt-secret".into(), 3600, pool.clone());
    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, role, allowed_namespaces, mfa_enabled, mfa_secret, created_at, updated_at)
         VALUES ('admin-id', 'admin', 'admin@test.com', '$2b$12$hash', 'admin', '', 0, '', datetime('now'), datetime('now'))",
    )
    .execute(&pool)
    .await
    .expect("seed admin");
    (pool, auth)
}

#[tokio::test]
async fn require_mfa_policy_defaults_false() {
    let (db, _) = setup().await;
    assert!(!SettingsService::require_mfa_enabled(&db).await.unwrap());
}

#[tokio::test]
async fn require_mfa_policy_can_be_enabled() {
    let (db, _) = setup().await;
    SettingsService::update_security_settings(
        &db,
        UpdateSecuritySettingsRequest {
            require_mfa: Some(true),
        },
    )
    .await
    .unwrap();
    assert!(SettingsService::require_mfa_enabled(&db).await.unwrap());
}

#[tokio::test]
async fn backup_codes_generate_and_consume() {
    let (_db, auth) = setup().await;
    let username = "admin";
    auth.set_mfa_enabled(username, true).await.unwrap();
    let codes = auth.generate_backup_codes(username).await.unwrap();
    assert_eq!(codes.len(), 10);
    let first = &codes[0];
    assert!(auth.verify_mfa_code(username, first).await.unwrap());
    assert!(!auth.verify_mfa_code(username, first).await.unwrap());
    assert_eq!(auth.backup_codes_remaining(username).await.unwrap(), 9);
}
