// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use ragnarok::config::Config;
use std::env;
use std::sync::Mutex;

// These tests modify shared env vars and MUST run sequentially.
// This mutex ensures serialization even under the default parallel test runner.
static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_default_config() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("PORT");
    env::remove_var("CORS_ORIGINS");
    env::remove_var("DATABASE_URL");
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-for-config-test");

    let config = Config::from_env().expect("Config should load with defaults");
    assert_eq!(config.port, 5010);
    assert_eq!(config.environment, "development");
    assert_eq!(config.jwt_secret, "test-secret-for-config-test");
    assert!(!config.is_production());

    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}

#[test]
fn test_config_port_parsing() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::set_var("PORT", "9090");
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-for-port");
    env::remove_var("DATABASE_URL");
    let config = Config::from_env().expect("Config should load");
    assert_eq!(config.port, 9090);
    env::remove_var("PORT");
    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}

#[test]
fn test_cors_origins_parsing() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::set_var(
        "CORS_ORIGINS",
        "http://localhost:3000,http://localhost:5010",
    );
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-for-cors");
    env::remove_var("DATABASE_URL");
    let config = Config::from_env().expect("Config should load");
    assert_eq!(config.cors_origins.len(), 2);
    assert_eq!(config.cors_origins[0], "http://localhost:3000");
    assert_eq!(config.cors_origins[1], "http://localhost:5010");
    env::remove_var("CORS_ORIGINS");
    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}

#[test]
fn test_cors_wildcard() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::set_var("CORS_ORIGINS", "*");
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-for-wildcard");
    env::remove_var("DATABASE_URL");
    let config = Config::from_env().expect("Config should load");
    assert!(config.cors_origins.iter().any(|o| o == "*"));
    env::remove_var("CORS_ORIGINS");
    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}

#[test]
fn test_production_rejects_default_jwt_secret() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::set_var("ENVIRONMENT", "production");
    env::remove_var("JWT_SECRET");
    env::remove_var("DATABASE_URL");
    let result = Config::from_env();
    assert!(
        result.is_err(),
        "Production should reject missing JWT secret"
    );
    env::set_var("ENVIRONMENT", "development");
}

#[test]
fn test_vm_initial_password_unset_has_no_server_default() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::remove_var("DATABASE_URL");
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-vm-pw");

    let config = Config::from_env().expect("Config should load");
    // No fixed default — VmService generates a random per-VM password instead
    // when neither this nor a per-request password is set (see vm_service.rs).
    assert!(config.vm_initial_password.is_none());

    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}

#[test]
fn test_vm_initial_password_whitespace_only_disables() {
    let _lock = ENV_LOCK.lock().unwrap();
    env::set_var("RAGNAROK_VM_INITIAL_PASSWORD", "  \t  ");
    env::remove_var("DATABASE_URL");
    env::set_var("ENVIRONMENT", "development");
    env::set_var("JWT_SECRET", "test-secret-vm-pw2");

    let config = Config::from_env().expect("Config should load");
    assert!(config.vm_initial_password.is_none());

    env::remove_var("RAGNAROK_VM_INITIAL_PASSWORD");
    env::remove_var("JWT_SECRET");
    env::remove_var("ENVIRONMENT");
}
