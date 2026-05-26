// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use totp_rs::{Algorithm, Secret, TOTP};

use crate::error::{AppError, Result};

pub fn generate_totp_secret(username: &str, issuer: &str) -> Result<(String, String)> {
    let secret = Secret::generate_secret();
    let secret_b32 = secret.to_encoded().to_string();
    let bytes = secret
        .to_bytes()
        .map_err(|e| AppError::Internal(format!("MFA secret bytes: {}", e)))?;
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        bytes,
        Some(issuer.to_string()),
        username.to_string(),
    )
    .map_err(|e| AppError::Internal(format!("TOTP init failed: {}", e)))?;
    let url = totp.get_url();
    Ok((secret_b32, url))
}

pub fn verify_totp(secret_b32: &str, code: &str) -> Result<bool> {
    if secret_b32.is_empty() {
        return Ok(false);
    }
    let secret = Secret::Encoded(secret_b32.to_string());
    let bytes = secret
        .to_bytes()
        .map_err(|e| AppError::Internal(format!("Invalid MFA secret: {}", e)))?;
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        bytes,
        None,
        String::new(),
    )
    .map_err(|e| AppError::Internal(format!("TOTP init failed: {}", e)))?;
    Ok(totp.check_current(code).unwrap_or(false))
}
