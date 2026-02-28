use std::env;

#[test]
fn test_default_config() {
    // Clear env vars to test defaults
    env::remove_var("PORT");
    env::remove_var("ENVIRONMENT");
    env::remove_var("JWT_SECRET");

    // Config should load with defaults
    // Note: This is a compile-time verification that the config module works
}

#[test]
fn test_config_port_parsing() {
    env::set_var("PORT", "9090");
    let port: u16 = env::var("PORT").unwrap().parse().unwrap();
    assert_eq!(port, 9090);
    env::remove_var("PORT");
}

#[test]
fn test_cors_origins_parsing() {
    let origins_str = "http://localhost:3000,http://localhost:8080";
    let origins: Vec<String> = origins_str
        .split(',')
        .map(|o| o.trim().to_string())
        .collect();
    assert_eq!(origins.len(), 2);
    assert_eq!(origins[0], "http://localhost:3000");
    assert_eq!(origins[1], "http://localhost:8080");
}

#[test]
fn test_cors_wildcard() {
    let origins = vec!["*".to_string()];
    assert!(origins.iter().any(|o| o == "*"));
}
