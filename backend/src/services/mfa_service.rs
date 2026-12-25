// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use totp_rs::{Algorithm, Builder, Secret, Totp};

use crate::error::{AppError, Result};

fn totp(secret: Secret, issuer: Option<&str>, account: &str) -> Result<Totp> {
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_skew(1)
        .with_step_duration(30)
        .with_secret(secret)
        .with_issuer(issuer)
        .with_account_name(account)
        .build()
        .map_err(|e| AppError::Internal(format!("TOTP init failed: {e}")))
}

pub fn generate_totp_secret(username: &str, issuer: &str) -> Result<(String, String)> {
    let secret = Secret::generate();
    let secret_b32 = secret.to_base32();
    let url = totp(secret, Some(issuer), username)?
        .to_url()
        .map_err(|e| AppError::Internal(format!("TOTP URL failed: {e}")))?;
    Ok((secret_b32, url))
}

pub fn verify_totp(secret_b32: &str, code: &str) -> Result<bool> {
    if secret_b32.is_empty() {
        return Ok(false);
    }
    let secret = Secret::try_from_base32(secret_b32)
        .map_err(|e| AppError::Internal(format!("Invalid MFA secret: {e}")))?;
    // The account name only appears in the URL, but the builder requires one.
    Ok(totp(secret, None, "verify")?.check_current(code).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generated_secret_verifies_its_current_code() {
        let (secret, url) = generate_totp_secret("alice", "Ragnarok").unwrap();
        assert!(url.starts_with("otpauth://totp/"));
        let code = totp(Secret::try_from_base32(&secret).unwrap(), None, "alice")
            .unwrap()
            .generate_current()
            .to_string();
        assert!(verify_totp(&secret, &code).unwrap());
    }
}
