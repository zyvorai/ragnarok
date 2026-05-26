// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Optional Postgres migration smoke test. Run with:
//! `POSTGRES_TEST_URL=postgres://user:pass@localhost/ragnarok_test cargo test -p ragnarok --test postgres_smoke -- --ignored`

use ragnarok::db::connect_and_migrate;
use ragnarok::services::audit_service::{AuditEntry, AuditService};

#[tokio::test]
#[ignore = "requires POSTGRES_TEST_URL and a running PostgreSQL instance"]
async fn postgres_migrations_and_audit_roundtrip() {
    let url = std::env::var("POSTGRES_TEST_URL")
        .expect("Set POSTGRES_TEST_URL to run this test");
    let db = connect_and_migrate(&url)
        .await
        .expect("postgres connect and migrate");
    let svc = AuditService::new(db);
    svc.log(AuditEntry {
        id: "pg-1".to_string(),
        timestamp: chrono::Utc::now(),
        username: "admin".to_string(),
        role: "Admin".to_string(),
        action: "test".to_string(),
        resource_type: "vm".to_string(),
        resource_id: "vm-1".to_string(),
        method: "GET".to_string(),
        path: "/test".to_string(),
        status_code: 200,
        request_id: None,
    })
    .await;
    let (entries, total) = svc.get_entries(10, 0).await;
    assert_eq!(total, 1);
    assert_eq!(entries[0].id, "pg-1");
}
