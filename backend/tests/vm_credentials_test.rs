// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use ragnarok::models::{is_valid_ssh_public_key_line, validate_vm_root_password};
use ragnarok::services::cloud_init_secret_name;

#[test]
fn validate_root_password_rejects_colon() {
    assert!(validate_vm_root_password("a:b").is_err());
}

#[test]
fn validate_root_password_accepts_changeme() {
    assert!(validate_vm_root_password("changeme").is_ok());
}

#[test]
fn ssh_key_accepts_sk_ed25519() {
    let k = "sk-ssh-ed25519@openssh.com AAAAC3NzaC1lZDI1NTE5AAAAIexample";
    assert!(is_valid_ssh_public_key_line(k));
}

#[test]
fn ssh_key_rejects_multiline() {
    assert!(!is_valid_ssh_public_key_line("ssh-rsa AAA\nBBB"));
}

#[test]
fn cloud_init_secret_name_is_stable() {
    assert_eq!(cloud_init_secret_name("web-1"), "web-1-ragnarok-ci");
}
