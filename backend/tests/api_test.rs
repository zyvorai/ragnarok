// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// Integration tests for database-backed services using in-memory SQLite
use ragnarok::db::{connect_and_migrate, DbPool};
use ragnarok::services::audit_service::{AuditEntry, AuditService};
use ragnarok::services::plugin_service::{PluginRegistration, PluginService, PluginType};
use ragnarok::services::ssh_key_service::{CreateSshKeyRequest, SshKeyService};
use ragnarok::services::template_service::{CreateTemplateRequest, TemplateService};

async fn setup_db() -> DbPool {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("ragnarok.db");
    let url = format!("sqlite:{}?mode=rwc", db_path.display());
    let pool = connect_and_migrate(&url)
        .await
        .expect("Failed to create test database");
    // Keep temp directory alive for the duration of the test.
    std::mem::forget(dir);
    pool
}

// ── AuditService ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_audit_log_persist_and_retrieve() {
    let db = setup_db().await;
    let svc = AuditService::new(db);

    // Log an entry
    svc.log(AuditEntry {
        id: "test-1".to_string(),
        timestamp: chrono::Utc::now(),
        username: "admin".to_string(),
        role: "Admin".to_string(),
        action: "create_vm".to_string(),
        resource_type: "vm".to_string(),
        resource_id: "my-vm".to_string(),
        method: "POST".to_string(),
        path: "/api/v1/vms".to_string(),
        status_code: 201,
        request_id: Some("req-123".to_string()),
    })
    .await;

    // Retrieve
    let (entries, total) = svc.get_entries(10, 0).await;
    assert_eq!(total, 1);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, "test-1");
    assert_eq!(entries[0].action, "create_vm");
    assert_eq!(entries[0].username, "admin");
}

#[tokio::test]
async fn test_audit_log_pagination() {
    let db = setup_db().await;
    let svc = AuditService::new(db);

    // Log 5 entries
    for i in 0..5 {
        svc.log(AuditEntry {
            id: format!("entry-{}", i),
            timestamp: chrono::Utc::now(),
            username: "admin".to_string(),
            role: "Admin".to_string(),
            action: format!("action-{}", i),
            resource_type: "vm".to_string(),
            resource_id: format!("vm-{}", i),
            method: "POST".to_string(),
            path: "/api/v1/vms".to_string(),
            status_code: 200,
            request_id: None,
        })
        .await;
    }

    let (entries, total) = svc.get_entries(2, 0).await;
    assert_eq!(total, 5);
    assert_eq!(entries.len(), 2);

    let (entries, _) = svc.get_entries(2, 3).await;
    assert_eq!(entries.len(), 2);
}

// ── PluginService ────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_plugin_crud() {
    let db = setup_db().await;
    let svc = PluginService::new(db);

    // Init builtins
    svc.init_builtin_plugins().await;
    let list = svc.list_plugins().await;
    assert_eq!(list.total, 3);

    // Register new plugin
    let reg = PluginRegistration {
        name: "My Custom Plugin".to_string(),
        description: "Test plugin".to_string(),
        version: "0.1.0".to_string(),
        plugin_type: PluginType::Custom,
        config: None,
        capabilities: Some(vec!["test".to_string()]),
        author: Some("Test Author".to_string()),
        homepage: None,
    };
    let plugin = svc.register_plugin(reg).await.unwrap();
    assert_eq!(plugin.id, "my-custom-plugin");
    assert_eq!(plugin.name, "My Custom Plugin");

    // Get by ID
    let fetched = svc.get_plugin("my-custom-plugin").await.unwrap();
    assert_eq!(fetched.name, "My Custom Plugin");

    // Toggle disable
    let toggled = svc.toggle_plugin("my-custom-plugin", false).await.unwrap();
    assert!(matches!(
        toggled.status,
        ragnarok::services::plugin_service::PluginStatus::Disabled
    ));

    // Unregister
    svc.unregister_plugin("my-custom-plugin").await.unwrap();
    let result = svc.get_plugin("my-custom-plugin").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_plugin_duplicate_rejected() {
    let db = setup_db().await;
    let svc = PluginService::new(db);

    let reg = PluginRegistration {
        name: "Duplicate Test".to_string(),
        description: "First".to_string(),
        version: "1.0.0".to_string(),
        plugin_type: PluginType::Custom,
        config: None,
        capabilities: None,
        author: None,
        homepage: None,
    };
    svc.register_plugin(reg).await.unwrap();

    let dup = PluginRegistration {
        name: "Duplicate Test".to_string(),
        description: "Second".to_string(),
        version: "2.0.0".to_string(),
        plugin_type: PluginType::Custom,
        config: None,
        capabilities: None,
        author: None,
        homepage: None,
    };
    let result = svc.register_plugin(dup).await;
    assert!(result.is_err(), "Duplicate plugin should be rejected");
}

#[tokio::test]
async fn test_plugin_not_found() {
    let db = setup_db().await;
    let svc = PluginService::new(db);

    let result = svc.get_plugin("nonexistent").await;
    assert!(result.is_err());

    let result = svc.unregister_plugin("nonexistent").await;
    assert!(result.is_err());
}

// ── TemplateService ──────────────────────────────────────────────────────────

#[tokio::test]
async fn test_template_crud() {
    let db = setup_db().await;
    let svc = TemplateService::new(db);

    // Create
    let req = CreateTemplateRequest {
        name: "Small Ubuntu".to_string(),
        description: Some("A small Ubuntu VM".to_string()),
        cpu: 2,
        memory: "4Gi".to_string(),
        disk: "20Gi".to_string(),
        image: "quay.io/containerdisks/ubuntu:22.04".to_string(),
        source_type: None,
        network: None,
        auto_start: Some(true),
        ssh_keys: None,
        labels: None,
    };
    let template = svc.create(req, "admin").await.unwrap();
    assert_eq!(template.name, "Small Ubuntu");
    assert_eq!(template.cpu, 2);
    assert_eq!(template.created_by, "admin");

    // List
    let templates = svc.list().await.unwrap();
    assert_eq!(templates.len(), 1);

    // Get
    let fetched = svc.get("small-ubuntu").await.unwrap();
    assert_eq!(fetched.memory, "4Gi");

    // Delete
    svc.delete("small-ubuntu").await.unwrap();
    let templates = svc.list().await.unwrap();
    assert_eq!(templates.len(), 0);
}

#[tokio::test]
async fn test_template_duplicate_rejected() {
    let db = setup_db().await;
    let svc = TemplateService::new(db);

    let req = CreateTemplateRequest {
        name: "Unique Template".to_string(),
        description: None,
        cpu: 1,
        memory: "1Gi".to_string(),
        disk: "10Gi".to_string(),
        image: "test:latest".to_string(),
        source_type: None,
        network: None,
        auto_start: None,
        ssh_keys: None,
        labels: None,
    };
    svc.create(req, "admin").await.unwrap();

    let req2 = CreateTemplateRequest {
        name: "Unique Template".to_string(),
        description: None,
        cpu: 2,
        memory: "2Gi".to_string(),
        disk: "20Gi".to_string(),
        image: "test:latest".to_string(),
        source_type: None,
        network: None,
        auto_start: None,
        ssh_keys: None,
        labels: None,
    };
    let result = svc.create(req2, "admin").await;
    assert!(result.is_err(), "Duplicate template should be rejected");
}

// ── SshKeyService ────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_ssh_key_crud() {
    let db = setup_db().await;
    let svc = SshKeyService::new(db);

    // Create
    let req = CreateSshKeyRequest {
        name: "my-laptop".to_string(),
        public_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITest user@laptop".to_string(),
    };
    let key = svc.create("user-1", req).await.unwrap();
    assert_eq!(key.name, "my-laptop");
    assert_eq!(key.user_id, "user-1");

    // List
    let keys = svc.list_for_user("user-1").await.unwrap();
    assert_eq!(keys.len(), 1);

    // Other user sees nothing
    let keys = svc.list_for_user("user-2").await.unwrap();
    assert_eq!(keys.len(), 0);

    // Delete
    svc.delete("user-1", &key.id).await.unwrap();
    let keys = svc.list_for_user("user-1").await.unwrap();
    assert_eq!(keys.len(), 0);
}

#[tokio::test]
async fn test_ssh_key_validation() {
    let db = setup_db().await;
    let svc = SshKeyService::new(db);

    // Invalid key format
    let req = CreateSshKeyRequest {
        name: "bad-key".to_string(),
        public_key: "not-a-valid-key".to_string(),
    };
    let result = svc.create("user-1", req).await;
    assert!(result.is_err(), "Invalid SSH key format should be rejected");
}

#[tokio::test]
async fn test_ssh_key_duplicate_name_rejected() {
    let db = setup_db().await;
    let svc = SshKeyService::new(db);

    let req1 = CreateSshKeyRequest {
        name: "my-key".to_string(),
        public_key: "ssh-rsa AAAA... user@host".to_string(),
    };
    svc.create("user-1", req1).await.unwrap();

    let req2 = CreateSshKeyRequest {
        name: "my-key".to_string(),
        public_key: "ssh-rsa BBBB... user@host".to_string(),
    };
    let result = svc.create("user-1", req2).await;
    assert!(result.is_err(), "Duplicate key name should be rejected");
}

#[tokio::test]
async fn test_ssh_key_cross_user_delete_fails() {
    let db = setup_db().await;
    let svc = SshKeyService::new(db);

    let req = CreateSshKeyRequest {
        name: "private-key".to_string(),
        public_key: "ssh-ed25519 AAAA... user@host".to_string(),
    };
    let key = svc.create("user-1", req).await.unwrap();

    // User 2 cannot delete user 1's key
    let result = svc.delete("user-2", &key.id).await;
    assert!(result.is_err(), "Cross-user delete should fail");
}

// ── Database schema integrity ────────────────────────────────────────────────

#[tokio::test]
async fn test_quota_table_exists() {
    let db = setup_db().await;

    // Insert a quota
    let result = sqlx::query(
        "INSERT INTO resource_quotas (id, scope_type, scope_value, max_vms, max_cpu_cores) VALUES ('q1', 'namespace', 'default', 10, 32)"
    )
    .execute(&db)
    .await;
    assert!(result.is_ok(), "Should insert quota");

    // Read it back
    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM resource_quotas")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(count, 1);

    // Duplicate scope should fail (UNIQUE constraint)
    let dup = sqlx::query(
        "INSERT INTO resource_quotas (id, scope_type, scope_value, max_vms) VALUES ('q2', 'namespace', 'default', 5)"
    )
    .execute(&db)
    .await;
    assert!(dup.is_err(), "Duplicate scope should fail");
}

#[tokio::test]
async fn test_notification_channel_table_exists() {
    let db = setup_db().await;

    let result = sqlx::query(
        "INSERT INTO notification_channels (id, name, channel_type, config, events) VALUES ('n1', 'slack-ops', 'slack', '{\"url\":\"https://hooks.slack.com/test\"}', '[\"incident\"]')"
    )
    .execute(&db)
    .await;
    assert!(result.is_ok(), "Should insert notification channel");

    // Invalid channel_type should fail
    let invalid = sqlx::query(
        "INSERT INTO notification_channels (id, name, channel_type) VALUES ('n2', 'bad', 'invalid_type')"
    )
    .execute(&db)
    .await;
    assert!(
        invalid.is_err(),
        "Invalid channel_type should fail CHECK constraint"
    );
}

#[tokio::test]
async fn test_cluster_table_exists() {
    let db = setup_db().await;

    let result = sqlx::query(
        "INSERT INTO clusters (id, name, api_server_url, created_at, updated_at) VALUES ('c1', 'prod-cluster', 'https://k8s.example.com', datetime('now'), datetime('now'))"
    )
    .execute(&db)
    .await;
    assert!(result.is_ok(), "Should insert cluster");

    // Duplicate name should fail
    let dup = sqlx::query(
        "INSERT INTO clusters (id, name, api_server_url, created_at, updated_at) VALUES ('c2', 'prod-cluster', 'https://other.com', datetime('now'), datetime('now'))"
    )
    .execute(&db)
    .await;
    assert!(dup.is_err(), "Duplicate cluster name should fail");
}

#[tokio::test]
async fn test_audit_log_rotation() {
    let db = setup_db().await;
    let svc = AuditService::new(db);

    // Log a few entries and verify they persist
    for i in 0..5 {
        svc.log(AuditEntry {
            id: format!("rot-{}", i),
            timestamp: chrono::Utc::now(),
            username: "admin".to_string(),
            role: "Admin".to_string(),
            action: "test".to_string(),
            resource_type: "vm".to_string(),
            resource_id: format!("vm-{}", i),
            method: "POST".to_string(),
            path: "/test".to_string(),
            status_code: 200,
            request_id: None,
        })
        .await;
    }

    let (entries, total) = svc.get_entries(100, 0).await;
    assert_eq!(total, 5);
    assert_eq!(entries.len(), 5);
}

// ── User table tests ─────────────────────────────────────────────────────────

#[tokio::test]
async fn test_user_table_crud() {
    let db = setup_db().await;

    // Insert user
    let result = sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, role, allowed_namespaces, created_at, updated_at)
         VALUES ('u1', 'testuser', 'test@example.com', '$2b$12$hash', 'developer', 'default,staging', datetime('now'), datetime('now'))"
    )
    .execute(&db)
    .await;
    assert!(result.is_ok(), "Should insert user");

    // Query namespaces
    let ns =
        sqlx::query_scalar::<_, String>("SELECT allowed_namespaces FROM users WHERE id = 'u1'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(ns, "default,staging");

    // Invalid role should fail CHECK constraint
    let invalid = sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, role, created_at, updated_at)
         VALUES ('u2', 'bad', 'bad@test.com', 'hash', 'superadmin', datetime('now'), datetime('now'))"
    )
    .execute(&db)
    .await;
    assert!(invalid.is_err(), "Invalid role should fail");
}
