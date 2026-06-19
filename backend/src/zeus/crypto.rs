// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use sha2::{Digest, Sha256};

pub fn encrypt_secret(plaintext: &str, jwt_secret: &str) -> String {
    let key = derive_key(jwt_secret);
    let encrypted: Vec<u8> = plaintext
        .bytes()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()])
        .collect();
    B64.encode(encrypted)
}

pub fn decrypt_secret(encoded: &str, jwt_secret: &str) -> Option<String> {
    let bytes = B64.decode(encoded).ok()?;
    let key = derive_key(jwt_secret);
    let decrypted: Vec<u8> = bytes
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()])
        .collect();
    String::from_utf8(decrypted).ok()
}

pub fn mask_api_key(key: &str) -> String {
    if key.len() <= 8 {
        return "****".to_string();
    }
    format!("{}...{}", &key[..4], &key[key.len() - 4..])
}

fn derive_key(jwt_secret: &str) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(jwt_secret.as_bytes());
    hasher.update(b"zeus-provider-key");
    hasher.finalize().to_vec()
}
