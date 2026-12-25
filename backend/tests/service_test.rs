// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// Unit tests for service layer functions and route utilities
use ragnarok::routes::validate_k8s_name;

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
