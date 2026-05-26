// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use regex::Regex;

#[test]
fn test_vm_name_validation_valid() {
    let re = Regex::new(r"^[a-z0-9][a-z0-9\-]*[a-z0-9]$|^[a-z0-9]$").unwrap();
    assert!(re.is_match("my-vm"));
    assert!(re.is_match("web-server-1"));
    assert!(re.is_match("a"));
    assert!(re.is_match("vm1"));
    assert!(re.is_match("test-vm-123"));
}

#[test]
fn test_vm_name_validation_invalid() {
    let re = Regex::new(r"^[a-z0-9][a-z0-9\-]*[a-z0-9]$|^[a-z0-9]$").unwrap();
    assert!(!re.is_match(""));
    assert!(!re.is_match("My-VM")); // uppercase
    assert!(!re.is_match("-invalid")); // starts with hyphen
    assert!(!re.is_match("invalid-")); // ends with hyphen
    assert!(!re.is_match("has space")); // spaces
    assert!(!re.is_match("has_underscore")); // underscores
}

#[test]
fn test_memory_format_validation() {
    let re = Regex::new(r"^\d+(Mi|Gi|Ki|M|G|K)$").unwrap();
    assert!(re.is_match("4Gi"));
    assert!(re.is_match("512Mi"));
    assert!(re.is_match("1G"));
    assert!(re.is_match("256Ki"));

    assert!(!re.is_match("4")); // no suffix
    assert!(!re.is_match("4gb")); // wrong case
    assert!(!re.is_match("")); // empty
    assert!(!re.is_match("abc")); // no number
}

#[test]
fn test_memory_parsing() {
    // Test Gi parsing
    let val: f64 = "8Gi".trim_end_matches("Gi").parse().unwrap();
    assert_eq!(val, 8.0);

    // Test Mi to Gi conversion
    let mi_val: f64 = "512Mi".trim_end_matches("Mi").parse().unwrap();
    let gi_val = mi_val / 1024.0;
    assert!((gi_val - 0.5).abs() < 0.001);
}
