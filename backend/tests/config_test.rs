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
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("PORT") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("CORS_ORIGINS") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("DATABASE_URL") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "development") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("JWT_SECRET", "test-secret-for-config-test") };

    let config = Config::from_env().expect("Config should load with defaults");
    assert_eq!(config.port, 5010);
    assert_eq!(config.environment, "development");
    assert_eq!(config.jwt_secret, "test-secret-for-config-test");
    assert!(!config.is_production());

    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("JWT_SECRET") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("ENVIRONMENT") };
}

#[test]
fn test_config_port_parsing() {
    let _lock = ENV_LOCK.lock().unwrap();
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("PORT", "9090") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "development") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("JWT_SECRET", "test-secret-for-port") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("DATABASE_URL") };
    let config = Config::from_env().expect("Config should load");
    assert_eq!(config.port, 9090);
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("PORT") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("JWT_SECRET") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("ENVIRONMENT") };
}

#[test]
fn test_cors_origins_parsing() {
    let _lock = ENV_LOCK.lock().unwrap();
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe {
        env::set_var(
            "CORS_ORIGINS",
            "http://localhost:3000,http://localhost:5010",
        )
    };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "development") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("JWT_SECRET", "test-secret-for-cors") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("DATABASE_URL") };
    let config = Config::from_env().expect("Config should load");
    assert_eq!(config.cors_origins.len(), 2);
    assert_eq!(config.cors_origins[0], "http://localhost:3000");
    assert_eq!(config.cors_origins[1], "http://localhost:5010");
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("CORS_ORIGINS") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("JWT_SECRET") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("ENVIRONMENT") };
}

#[test]
fn test_cors_wildcard() {
    let _lock = ENV_LOCK.lock().unwrap();
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("CORS_ORIGINS", "*") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "development") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("JWT_SECRET", "test-secret-for-wildcard") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("DATABASE_URL") };
    let config = Config::from_env().expect("Config should load");
    assert!(config.cors_origins.iter().any(|o| o == "*"));
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("CORS_ORIGINS") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("JWT_SECRET") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("ENVIRONMENT") };
}

#[test]
fn test_production_rejects_default_jwt_secret() {
    let _lock = ENV_LOCK.lock().unwrap();
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "production") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("JWT_SECRET") };
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::remove_var("DATABASE_URL") };
    let result = Config::from_env();
    assert!(
        result.is_err(),
        "Production should reject missing JWT secret"
    );
    // SAFETY: set before the test starts any other thread that reads the environment.
    unsafe { env::set_var("ENVIRONMENT", "development") };
}
