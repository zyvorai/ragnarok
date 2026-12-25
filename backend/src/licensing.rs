// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ed25519-signed trial token enforcement (same design as Veyron).
//!
//! Evaluation requires a cryptographically signed `trial.token` (or
//! `RAGNAROK_TRIAL_TOKEN` / `RAGNAROK_LICENSE_KEY`). The binary embeds only the
//! **public** key; Zyvor sales holds the private key (`scripts/trial-tool.py`).
//!
//! Expiry lives in the token (`exp` claim). There is no `license_state` /
//! `first_seen_at` server clock — wiping the database cannot extend a trial.
//! Product tag `ragnarok-trial` blocks cross-product token reuse.
//!
//! Mint only from this private repo. Never ship `scripts/trial-tool.py` or
//! `secrets/` in FluxVM / customer packages.

use std::path::PathBuf;

use base64::Engine;
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

use crate::db::DbPool;
use crate::error::Result;

pub const TRIAL_DAYS: i64 = 30;
pub const PRODUCT_TAG: &str = "ragnarok-trial";
pub const SALES_EMAIL: &str = "sales@zyvor.dev";

/// Raw Ed25519 public key (32 bytes), standard base64. Rotate with
/// `python3 scripts/trial-tool.py keygen` and paste the new value here.
pub const TRIAL_PUBLIC_KEY_B64: &str = "/tdiQK0iD02BIIZJTmel4Sw8coanUSFWFxT9DzTf6TI=";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TrialClaims {
    sub: String,
    iat: i64,
    exp: i64,
    product: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatus {
    /// A valid sales-issued signed trial/commercial token is present and unexpired.
    pub licensed: bool,
    pub trial_active: bool,
    pub trial_expired: bool,
    pub trial_days_remaining: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub licensee: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_expires_at: Option<String>,
    pub contact: String,
    pub design: String,
}

fn public_key_b64() -> String {
    std::env::var("RAGNAROK_TRIAL_PUBLIC_KEY_B64")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| TRIAL_PUBLIC_KEY_B64.to_string())
}

fn decoding_key() -> Option<DecodingKey> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(public_key_b64().trim())
        .ok()?;
    Some(DecodingKey::from_ed_der(&raw))
}

fn candidate_token_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        paths.push(dir.join("trial.token"));
    }
    if let Ok(file) = std::env::var("RAGNAROK_TRIAL_TOKEN_FILE") {
        let t = file.trim();
        if !t.is_empty() {
            paths.push(PathBuf::from(t));
        }
    }
    paths.push(PathBuf::from("/app/trial.token"));
    paths.push(PathBuf::from("trial.token"));
    if let Ok(home) = std::env::var("HOME") {
        paths.push(PathBuf::from(home).join(".config/ragnarok/trial.token"));
    }
    paths
}

fn locate_token(explicit: Option<&str>) -> Option<String> {
    if let Some(t) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(t.to_string());
    }
    for key in ["RAGNAROK_TRIAL_TOKEN", "RAGNAROK_LICENSE_KEY"] {
        if let Ok(t) = std::env::var(key) {
            let t = t.trim().to_string();
            if !t.is_empty() {
                return Some(t);
            }
        }
    }
    for p in candidate_token_paths() {
        if let Ok(s) = std::fs::read_to_string(&p) {
            let s = s.trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn verify(token: &str) -> std::result::Result<TrialClaims, String> {
    let key = decoding_key().ok_or_else(|| "trial public key is missing or corrupt".to_string())?;
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.validate_exp = true;
    validation.validate_aud = false;
    let data = decode::<TrialClaims>(token.trim(), &key, &validation)
        .map_err(|e| format!("invalid or expired trial token ({e})"))?;
    if data.claims.product != PRODUCT_TAG {
        return Err("token was not issued for this product".to_string());
    }
    Ok(data.claims)
}

/// Return `(valid, licensee, key_expires_iso)`.
pub fn parse_license_key(raw: Option<&str>) -> (bool, Option<String>, Option<String>) {
    let Some(token) = locate_token(raw) else {
        return (false, None, None);
    };
    match verify(&token) {
        Ok(claims) => {
            let exp_iso = DateTime::from_timestamp(claims.exp, 0)
                .map(|dt| dt.date_naive().format("%Y-%m-%d").to_string());
            (true, Some(claims.sub).filter(|s| !s.is_empty()), exp_iso)
        }
        Err(_) => (false, None, None),
    }
}

/// `db` retained for call-site compatibility; unused (no server clock).
pub async fn status(_db: &DbPool, license_key: &Option<String>) -> Result<LicenseStatus> {
    let token = locate_token(license_key.as_deref());
    let Some(token) = token else {
        return Ok(LicenseStatus {
            licensed: false,
            trial_active: false,
            trial_expired: true,
            trial_days_remaining: 0,
            licensee: None,
            key_expires_at: None,
            contact: SALES_EMAIL.to_string(),
            design: "signed-trial-token".to_string(),
        });
    };

    match verify(&token) {
        Ok(claims) => {
            let now = Utc::now().timestamp();
            let remaining = ((claims.exp - now) / 86_400).max(0);
            let expired = now >= claims.exp;
            let exp_iso = DateTime::from_timestamp(claims.exp, 0)
                .map(|dt| dt.date_naive().format("%Y-%m-%d").to_string());
            Ok(LicenseStatus {
                licensed: !expired,
                trial_active: !expired,
                trial_expired: expired,
                trial_days_remaining: remaining,
                licensee: Some(claims.sub).filter(|s| !s.is_empty()),
                key_expires_at: exp_iso,
                contact: SALES_EMAIL.to_string(),
                design: "signed-trial-token".to_string(),
            })
        }
        Err(_) => Ok(LicenseStatus {
            licensed: false,
            trial_active: false,
            trial_expired: true,
            trial_days_remaining: 0,
            licensee: None,
            key_expires_at: None,
            contact: SALES_EMAIL.to_string(),
            design: "signed-trial-token".to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{EncodingKey, Header, encode};
    use ring::rand::SystemRandom;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use std::sync::Mutex;

    /// Tests mutate `RAGNAROK_TRIAL_PUBLIC_KEY_B64`; serialize to avoid parallel races.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn issue_with_ephemeral(who: &str, days: i64, expired: bool) -> (String, String) {
        let rng = SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).expect("keygen");
        let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("parse");
        let pub_b64 = base64::engine::general_purpose::STANDARD.encode(pair.public_key().as_ref());
        let now = Utc::now().timestamp();
        let (iat, exp) = if expired {
            (now - 60 * 86_400, now - 30 * 86_400)
        } else {
            (now, now + days * 86_400)
        };
        let claims = TrialClaims {
            sub: who.to_string(),
            iat,
            exp,
            product: PRODUCT_TAG.to_string(),
        };
        let key = EncodingKey::from_ed_der(pkcs8.as_ref());
        let token = encode(&Header::new(Algorithm::EdDSA), &claims, &key).expect("encode");
        (token, pub_b64)
    }

    #[test]
    fn mint_and_parse_roundtrip() {
        let _guard = ENV_LOCK.lock().expect("env lock");
        let (token, pub_b64) = issue_with_ephemeral("Acme Corp", 30, false);
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::set_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64", &pub_b64) };
        let (ok, who, exp) = parse_license_key(Some(&token));
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::remove_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64") };
        assert!(ok, "token={token}");
        assert_eq!(who.as_deref(), Some("Acme Corp"));
        assert!(exp.is_some());
    }

    #[test]
    fn empty_or_garbage_rejected() {
        assert!(!parse_license_key(None).0);
        assert!(!parse_license_key(Some("")).0);
        assert!(!parse_license_key(Some("not-a-key")).0);
    }

    #[test]
    fn expired_token_rejected() {
        let _guard = ENV_LOCK.lock().expect("env lock");
        let (token, pub_b64) = issue_with_ephemeral("Old", 30, true);
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::set_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64", &pub_b64) };
        let ok = parse_license_key(Some(&token)).0;
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::remove_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64") };
        assert!(!ok);
    }

    #[test]
    fn wrong_product_rejected() {
        let _guard = ENV_LOCK.lock().expect("env lock");
        let rng = SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let pub_b64 = base64::engine::general_purpose::STANDARD.encode(pair.public_key().as_ref());
        let now = Utc::now().timestamp();
        let claims = TrialClaims {
            sub: "x".into(),
            iat: now,
            exp: now + 30 * 86_400,
            product: "veyron-trial".into(),
        };
        let key = EncodingKey::from_ed_der(pkcs8.as_ref());
        let token = encode(&Header::new(Algorithm::EdDSA), &claims, &key).unwrap();
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::set_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64", &pub_b64) };
        let ok = parse_license_key(Some(&token)).0;
        // SAFETY: every test that touches the variable holds ENV_LOCK.
        unsafe { std::env::remove_var("RAGNAROK_TRIAL_PUBLIC_KEY_B64") };
        assert!(!ok);
    }
}
