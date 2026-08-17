// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// Unit tests for service layer functions and route utilities
use ragnarok::routes::{
    parse_vm_id, parse_vm_id_with_ns_check, validate_k8s_name, validate_memory_format,
    validate_selector_value, PaginatedResponse, PaginationParams,
};
use ragnarok::services::metrics_service::MetricsService;

// ── parse_vm_id ──────────────────────────────────────────────────────────────

#[test]
fn test_parse_vm_id_simple_name() {
    let (ns, name) = parse_vm_id("my-vm", "default").unwrap();
    assert_eq!(ns, "default");
    assert_eq!(name, "my-vm");
}

#[test]
fn test_parse_vm_id_with_namespace() {
    let (ns, name) = parse_vm_id("default/my-vm", "default").unwrap();
    assert_eq!(ns, "default");
    assert_eq!(name, "my-vm");
}

#[test]
fn test_parse_vm_id_cross_namespace_rejected() {
    let result = parse_vm_id("other-ns/my-vm", "default");
    assert!(result.is_err(), "Cross-namespace access should be rejected");
    let err = format!("{}", result.unwrap_err());
    assert!(err.contains("Access denied") || err.contains("Forbidden"));
}

#[test]
fn test_parse_vm_id_invalid_name() {
    let result = parse_vm_id("INVALID", "default");
    assert!(result.is_err(), "Uppercase name should be rejected");
}

#[test]
fn test_parse_vm_id_empty_name() {
    let result = parse_vm_id("default/", "default");
    assert!(result.is_err(), "Empty name should be rejected");
}

// ── parse_vm_id_with_ns_check ────────────────────────────────────────────────

#[test]
fn test_ns_check_empty_allows_default_only() {
    // Empty allowed_namespaces should restrict to default_namespace
    let result = parse_vm_id_with_ns_check("prod/my-vm", "default", &[], "viewer");
    assert!(result.is_err());

    let result = parse_vm_id_with_ns_check("default/my-vm", "default", &[], "viewer");
    assert!(result.is_ok());
}

#[test]
fn test_ns_check_explicit_namespaces() {
    let allowed = vec!["prod".to_string(), "staging".to_string()];

    let result = parse_vm_id_with_ns_check("prod/my-vm", "default", &allowed, "developer");
    assert!(result.is_ok());

    let result = parse_vm_id_with_ns_check("staging/my-vm", "default", &allowed, "developer");
    assert!(result.is_ok());

    let result = parse_vm_id_with_ns_check("dev/my-vm", "default", &allowed, "developer");
    assert!(result.is_err(), "Unlisted namespace should be rejected");
}

#[test]
fn namespaces_for_claims_uses_allowed_list() {
    use ragnarok::routes::namespaces_for_claims;
    use ragnarok::services::auth_service::Claims;

    let claims = Claims {
        sub: "u1".into(),
        username: "dev".into(),
        role: "developer".into(),
        allowed_namespaces: vec!["team-a".into(), "team-b".into()],
        extra_permissions: vec![],
        custom_role_id: None,
        jti: None,
        exp: 0,
        iat: 0,
        token_type: "access".into(),
    };
    let ns = namespaces_for_claims(&claims, "default");
    assert_eq!(ns, vec!["team-a", "team-b"]);
}

#[test]
fn admin_vm_list_scope_is_cluster_wide() {
    use ragnarok::namespace_scope::NamespaceScope;
    use ragnarok::routes::namespace_scope_for_claims;
    use ragnarok::services::auth_service::Claims;

    let claims = Claims {
        sub: "u1".into(),
        username: "admin".into(),
        role: "admin".into(),
        allowed_namespaces: vec![],
        extra_permissions: vec![],
        custom_role_id: None,
        jti: None,
        exp: 0,
        iat: 0,
        token_type: "access".into(),
    };
    assert!(matches!(
        namespace_scope_for_claims(&claims, "ragnarok-vms"),
        NamespaceScope::ClusterWide
    ));
}

#[test]
fn admin_may_access_any_namespace() {
    let result = parse_vm_id_with_ns_check("other-ns/my-vm", "default", &[], "admin");
    assert!(result.is_ok());
    let (ns, name) = result.unwrap();
    assert_eq!(ns, "other-ns");
    assert_eq!(name, "my-vm");
}

// ── validate_k8s_name ────────────────────────────────────────────────────────

#[test]
fn test_validate_k8s_name_valid() {
    assert!(validate_k8s_name("my-vm", "VM name").is_ok());
    assert!(validate_k8s_name("a", "VM name").is_ok());
    assert!(validate_k8s_name("vm-123-test", "VM name").is_ok());
}

#[test]
fn test_validate_k8s_name_invalid() {
    assert!(validate_k8s_name("", "VM name").is_err());
    assert!(validate_k8s_name("MY-VM", "VM name").is_err());
    assert!(validate_k8s_name("-invalid", "VM name").is_err());
    assert!(validate_k8s_name("has space", "VM name").is_err());
}

// ── validate_memory_format ───────────────────────────────────────────────────

#[test]
fn test_validate_memory_valid() {
    assert!(validate_memory_format("4Gi").is_ok());
    assert!(validate_memory_format("512Mi").is_ok());
    assert!(validate_memory_format("1Ti").is_ok());
    assert!(validate_memory_format("0.5Gi").is_ok());
}

#[test]
fn test_validate_memory_invalid() {
    assert!(validate_memory_format("4gb").is_err());
    assert!(validate_memory_format("").is_err());
    assert!(validate_memory_format("abc").is_err());
}

// ── validate_selector_value ──────────────────────────────────────────────────

#[test]
fn test_validate_selector_value_valid() {
    assert!(validate_selector_value("my-vm", "Resource").is_ok());
    assert!(validate_selector_value("a", "Resource").is_ok());
}

#[test]
fn test_validate_selector_value_invalid() {
    assert!(validate_selector_value("", "Resource").is_err());
    let long = "a".repeat(64);
    assert!(validate_selector_value(&long, "Resource").is_err());
}

// ── PaginatedResponse ────────────────────────────────────────────────────────

#[test]
fn test_pagination_empty() {
    let params = PaginationParams {
        page: None,
        per_page: None,
        search: None,
    };
    let response: PaginatedResponse<i32> = PaginatedResponse::from_vec(vec![], &params);
    assert_eq!(response.items.len(), 0);
    assert_eq!(response.total, 0);
    assert_eq!(response.page, 1);
    assert_eq!(response.total_pages, 1);
}

#[test]
fn test_pagination_single_page() {
    let items: Vec<i32> = (1..=5).collect();
    let params = PaginationParams {
        page: Some(1),
        per_page: Some(10),
        search: None,
    };
    let response = PaginatedResponse::from_vec(items, &params);
    assert_eq!(response.items.len(), 5);
    assert_eq!(response.total, 5);
    assert_eq!(response.page, 1);
    assert_eq!(response.total_pages, 1);
}

#[test]
fn test_pagination_multi_page() {
    let items: Vec<i32> = (1..=25).collect();
    let params = PaginationParams {
        page: Some(2),
        per_page: Some(10),
        search: None,
    };
    let response = PaginatedResponse::from_vec(items, &params);
    assert_eq!(response.items.len(), 10);
    assert_eq!(response.items[0], 11);
    assert_eq!(response.total, 25);
    assert_eq!(response.page, 2);
    assert_eq!(response.total_pages, 3);
}

#[test]
fn test_pagination_last_page_partial() {
    let items: Vec<i32> = (1..=23).collect();
    let params = PaginationParams {
        page: Some(3),
        per_page: Some(10),
        search: None,
    };
    let response = PaginatedResponse::from_vec(items, &params);
    assert_eq!(response.items.len(), 3);
    assert_eq!(response.items[0], 21);
    assert_eq!(response.total_pages, 3);
}

#[test]
fn test_pagination_clamps_per_page() {
    let params = PaginationParams {
        page: Some(1),
        per_page: Some(999),
        search: None,
    };
    // per_page is clamped to 200
    assert_eq!(params.per_page(), 200);
}

#[test]
fn test_pagination_page_minimum() {
    let params = PaginationParams {
        page: Some(0),
        per_page: None,
        search: None,
    };
    assert_eq!(params.page(), 1);
}

// ── PromQL label validation ──────────────────────────────────────────────────

#[test]
fn test_promql_label_valid() {
    assert!(MetricsService::validate_promql_label("my-vm").is_ok());
    assert!(MetricsService::validate_promql_label("vm.test-123").is_ok());
    assert!(MetricsService::validate_promql_label("a").is_ok());
}

#[test]
fn test_promql_label_rejects_injection() {
    // These could be used for PromQL injection
    assert!(MetricsService::validate_promql_label("").is_err());
    assert!(MetricsService::validate_promql_label("vm\"}; drop").is_err());
    assert!(MetricsService::validate_promql_label("vm{label=").is_err());
    assert!(MetricsService::validate_promql_label("-starts-with-dash").is_err());
}

// ── Memory/disk parsing ──────────────────────────────────────────────────────

#[test]
fn test_parse_memory_all_formats() {
    use ragnarok::ai::resource_optimizer::{parse_disk_size, parse_memory};

    assert!((parse_memory("4Gi") - 4.0).abs() < f64::EPSILON);
    assert!((parse_memory("4G") - 4.0).abs() < f64::EPSILON);
    assert!((parse_memory("512Mi") - 0.5).abs() < f64::EPSILON);
    assert!((parse_memory("1024Ki") - 0.0009765625).abs() < 0.001);

    assert!((parse_disk_size("20Gi") - 20.0).abs() < f64::EPSILON);
    assert!((parse_disk_size("unknown") - 0.0).abs() < f64::EPSILON);
    assert!((parse_disk_size("") - 0.0).abs() < f64::EPSILON);
}
