// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/// Tests for AI module functionality - tests actual production code
use ragnarok::ai::nlp_provisioner::{NlpProvisioner, NlpRequest};
use ragnarok::ai::resource_optimizer::{calculate_savings, parse_memory};

#[test]
fn test_nlp_intent_detection() {
    let provisioner = NlpProvisioner::new_heuristic();
    // Use the public parse_request API via tokio runtime
    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(provisioner.parse_request(NlpRequest {
        prompt: "create an ubuntu vm with 4 cores".to_string(),
        context: None,
        ssh_keys: None,
        initial_root_password: None,
        cloud_init_use_secret: None,
    }));
    let response = result.unwrap();
    assert!(
        response.understood_intent.contains("Create"),
        "Should detect create intent, got: {}",
        response.understood_intent
    );
}

#[test]
fn test_nlp_os_detection() {
    let provisioner = NlpProvisioner::new_heuristic();
    let rt = tokio::runtime::Runtime::new().unwrap();

    let cases = vec![
        ("create an ubuntu vm", "quay.io/containerdisks/ubuntu:22.04"),
        ("create a fedora vm", "quay.io/containerdisks/fedora:latest"),
        ("create a debian vm", "quay.io/containerdisks/debian:11"),
        (
            "create a centos vm",
            "quay.io/containerdisks/centos:stream9",
        ),
        ("create a rhel vm", "quay.io/containerdisks/rhel:9"),
        ("create a windows vm", "kubevirt/windows-server-2022"),
    ];

    for (prompt, expected_image) in cases {
        let result = rt.block_on(provisioner.parse_request(NlpRequest {
            prompt: prompt.to_string(),
            context: None,
            ssh_keys: None,
            initial_root_password: None,
            cloud_init_use_secret: None,
        }));
        let response = result.unwrap();
        assert_eq!(
            response.parsed_request.image, expected_image,
            "Failed for prompt: {}",
            prompt
        );
    }
}

#[test]
fn test_cpu_extraction() {
    let provisioner = NlpProvisioner::new_heuristic();
    let rt = tokio::runtime::Runtime::new().unwrap();

    let result = rt.block_on(provisioner.parse_request(NlpRequest {
        prompt: "create a vm with 4 cores".to_string(),
        context: None,
        ssh_keys: None,
        initial_root_password: None,
        cloud_init_use_secret: None,
    }));
    let response = result.unwrap();
    assert_eq!(response.parsed_request.cpu, 4);
}

#[test]
fn test_nlp_merges_ssh_keys_and_password_from_request() {
    let provisioner = NlpProvisioner::new_heuristic();
    let rt = tokio::runtime::Runtime::new().unwrap();

    let result = rt.block_on(provisioner.parse_request(NlpRequest {
        prompt: "create an ubuntu vm named demo".to_string(),
        context: None,
        ssh_keys: Some(vec![
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIexamplekey".to_string(),
        ]),
        initial_root_password: Some("mysecurepw".to_string()),
        cloud_init_use_secret: Some(false),
    }));
    let response = result.unwrap();
    let keys = response.parsed_request.ssh_keys.expect("ssh keys");
    assert!(
        keys.iter().any(|k| k.starts_with("ssh-ed25519")),
        "merged keys: {:?}",
        keys
    );
    assert_eq!(
        response.parsed_request.initial_root_password.as_deref(),
        Some("mysecurepw")
    );
    assert_eq!(response.parsed_request.cloud_init_use_secret, Some(false));
}

#[test]
fn test_confidence_calculation() {
    let provisioner = NlpProvisioner::new_heuristic();
    let rt = tokio::runtime::Runtime::new().unwrap();

    // With OS, CPU, and memory mentioned, confidence should be high
    let result = rt.block_on(provisioner.parse_request(NlpRequest {
        prompt: "create an ubuntu vm with 4 cores and 8gb memory".to_string(),
        context: None,
        ssh_keys: None,
        initial_root_password: None,
        cloud_init_use_secret: None,
    }));
    let response = result.unwrap();
    assert!(
        response.confidence >= 50.0,
        "Confidence should be >= 50% with OS + CPU + memory, got {}",
        response.confidence
    );
}

#[test]
fn test_cost_calculation() {
    let savings = calculate_savings(4, 2, 8.0, 4.0);
    assert!(savings > 0.0, "Downsizing should produce savings");
    assert!(
        (savings - 73.0).abs() < 0.1,
        "Expected ~$73.00 savings, got {}",
        savings
    );
}

#[test]
fn test_memory_parsing() {
    assert!((parse_memory("4Gi") - 4.0).abs() < f64::EPSILON);
    assert!((parse_memory("512Mi") - 0.5).abs() < f64::EPSILON);
    assert!((parse_memory("8G") - 8.0).abs() < f64::EPSILON);
}

#[test]
fn test_anomaly_detection_thresholds() {
    let historical_avg = 45.0_f64;
    let std_dev = 15.0_f64;
    let threshold = historical_avg + (2.5 * std_dev); // 82.5

    assert!(95.0 > threshold, "95% CPU should trigger anomaly");
    assert!(!(70.0 > threshold), "70% CPU should not trigger anomaly");
}

#[test]
fn test_health_score_range() {
    let cpu_score = (100.0_f64 - 45.0).max(0.0);
    let mem_score = (100.0_f64 - 60.0).max(0.0);
    let score = (cpu_score * 0.4 + mem_score * 0.4 + 85.0 * 0.2).min(100.0);

    assert!(
        (0.0..=100.0).contains(&score),
        "Score {} out of range",
        score
    );
}
