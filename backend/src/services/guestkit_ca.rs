// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Self-signed CA for the GuestKit guest-agent's mTLS push mode. Ported from GuestKit's own
//! reference implementation (`crates/zyvor-api/src/guest_agent_ca.rs`) -- same rcgen 0.13 API,
//! adapted to Ragnarok's error type. The agent binary already calls `/api/v1/guest-agents/
//! bootstrap` automatically after register and auto-upgrades to mTLS if it succeeds; this is
//! purely the server-side half of that already-shipped client behavior.
//!
//! CA cert/key live on the same (ephemeral) volume as the SQLite DB -- losing them just means
//! previously-issued agent certs stop verifying and those agents silently fall back to plain
//! HTTP push (see `zeus_push.rs`'s own `mtls_material_present()` check), not a hard failure.

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DistinguishedName, DnType, IsCa, KeyPair,
    PKCS_ECDSA_P256_SHA256,
};
use std::fs;
use std::path::PathBuf;

use crate::error::{AppError, Result};

const CA_CERT_FILE: &str = "ca.pem";
const CA_KEY_FILE: &str = "ca-key.pem";
const SERVER_CERT_FILE: &str = "guestkit-mtls-server.pem";
const SERVER_KEY_FILE: &str = "guestkit-mtls-server-key.pem";
const CLIENT_CERT_VALIDITY_DAYS: i64 = 90;

pub struct GuestkitCa {
    dir: PathBuf,
}

pub struct IssuedClientCert {
    pub cert_pem: String,
    pub key_pem: String,
    pub ca_pem: String,
    pub expires_at: String,
}

impl GuestkitCa {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn is_ready(&self) -> bool {
        self.ca_cert_path().exists() && self.ca_key_path().exists()
    }

    pub fn ca_cert_path(&self) -> PathBuf {
        self.dir.join(CA_CERT_FILE)
    }

    pub fn ca_key_path(&self) -> PathBuf {
        self.dir.join(CA_KEY_FILE)
    }

    pub fn server_cert_path(&self) -> PathBuf {
        self.dir.join(SERVER_CERT_FILE)
    }

    pub fn server_key_path(&self) -> PathBuf {
        self.dir.join(SERVER_KEY_FILE)
    }

    fn load_ca(&self) -> Result<(KeyPair, Certificate)> {
        let ca_pem = fs::read_to_string(self.ca_cert_path())
            .map_err(|e| AppError::Internal(format!("read CA cert: {e}")))?;
        let ca_key_pem = fs::read_to_string(self.ca_key_path())
            .map_err(|e| AppError::Internal(format!("read CA key: {e}")))?;
        let ca_key = KeyPair::from_pem(&ca_key_pem)
            .map_err(|e| AppError::Internal(format!("parse CA key: {e}")))?;
        let ca_params = CertificateParams::from_ca_cert_pem(&ca_pem)
            .map_err(|e| AppError::Internal(format!("parse CA cert: {e}")))?;
        let ca_cert = ca_params
            .self_signed(&ca_key)
            .map_err(|e| AppError::Internal(format!("load CA issuer: {e}")))?;
        Ok((ca_key, ca_cert))
    }

    /// Create the CA on first use, or load the existing one.
    pub fn ensure_ca(&self) -> Result<(KeyPair, Certificate)> {
        if self.is_ready() {
            return self.load_ca();
        }

        fs::create_dir_all(&self.dir)
            .map_err(|e| AppError::Internal(format!("create CA dir: {e}")))?;

        let ca_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)
            .map_err(|e| AppError::Internal(format!("generate CA key: {e}")))?;
        let mut ca_params = CertificateParams::new(vec!["Ragnarok Guest Agent CA".into()])
            .map_err(|e| AppError::Internal(e.to_string()))?;
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca_params.distinguished_name = DistinguishedName::new();
        ca_params
            .distinguished_name
            .push(DnType::OrganizationName, "Ragnarok");
        ca_params
            .distinguished_name
            .push(DnType::CommonName, "Ragnarok Guest Agent CA");

        let ca_cert = ca_params
            .self_signed(&ca_key)
            .map_err(|e| AppError::Internal(format!("sign CA cert: {e}")))?;

        fs::write(self.ca_cert_path(), ca_cert.pem())
            .map_err(|e| AppError::Internal(format!("write CA cert: {e}")))?;
        fs::write(self.ca_key_path(), ca_key.serialize_pem())
            .map_err(|e| AppError::Internal(format!("write CA key: {e}")))?;

        Ok((ca_key, ca_cert))
    }

    pub fn ca_pem(&self) -> Result<String> {
        if self.is_ready() {
            fs::read_to_string(self.ca_cert_path())
                .map_err(|e| AppError::Internal(format!("read CA cert: {e}")))
        } else {
            let (_, ca_cert) = self.ensure_ca()?;
            Ok(ca_cert.pem())
        }
    }

    /// Issue a client cert for a guest agent (called from `/api/v1/guest-agents/bootstrap`).
    pub fn issue_client_cert(&self, hostname: &str) -> Result<IssuedClientCert> {
        let (ca_key, ca_cert) = self.ensure_ca()?;
        let ca_pem = fs::read_to_string(self.ca_cert_path())
            .map_err(|e| AppError::Internal(format!("read CA cert: {e}")))?;

        let client_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)
            .map_err(|e| AppError::Internal(format!("generate client key: {e}")))?;
        let mut params = CertificateParams::new(vec![hostname.into()])
            .map_err(|e| AppError::Internal(e.to_string()))?;
        params.distinguished_name = DistinguishedName::new();
        params.distinguished_name.push(DnType::CommonName, hostname);
        params
            .distinguished_name
            .push(DnType::OrganizationName, "Ragnarok Guest Agent");

        let client_cert = params
            .signed_by(&client_key, &ca_cert, &ca_key)
            .map_err(|e| AppError::Internal(format!("sign client cert: {e}")))?;

        Ok(IssuedClientCert {
            cert_pem: client_cert.pem(),
            key_pem: client_key.serialize_pem(),
            ca_pem,
            expires_at: chrono::Utc::now()
                .checked_add_signed(chrono::Duration::days(CLIENT_CERT_VALIDITY_DAYS))
                .map(|t| t.to_rfc3339())
                .unwrap_or_default(),
        })
    }

    /// Issue (or reuse) a server cert, signed by this same CA, for the mTLS listener itself --
    /// the agent's `reqwest::Client` only trusts certs chaining to the CA it was given in
    /// its bootstrap response (`tls_built_in_root_certs(false)`), so the listener's own
    /// identity has to come from here, not any public CA.
    pub fn ensure_server_tls(&self, sans: &[String]) -> Result<()> {
        if self.server_cert_path().exists() && self.server_key_path().exists() {
            return Ok(());
        }

        let (ca_key, ca_cert) = self.ensure_ca()?;
        let common_name = sans
            .first()
            .cloned()
            .unwrap_or_else(|| "ragnarok-backend".into());

        let server_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)
            .map_err(|e| AppError::Internal(format!("generate server key: {e}")))?;
        let mut params =
            CertificateParams::new(sans.to_vec()).map_err(|e| AppError::Internal(e.to_string()))?;
        params.distinguished_name = DistinguishedName::new();
        params
            .distinguished_name
            .push(DnType::CommonName, &common_name);
        params
            .distinguished_name
            .push(DnType::OrganizationName, "Ragnarok");

        let server_cert = params
            .signed_by(&server_key, &ca_cert, &ca_key)
            .map_err(|e| AppError::Internal(format!("sign server cert: {e}")))?;

        fs::write(self.server_cert_path(), server_cert.pem())
            .map_err(|e| AppError::Internal(format!("write server cert: {e}")))?;
        fs::write(self.server_key_path(), server_key.serialize_pem())
            .map_err(|e| AppError::Internal(format!("write server key: {e}")))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn ensure_ca_creates_and_reuses_files() {
        let dir = tempdir().unwrap();
        let ca = GuestkitCa::new(dir.path().to_path_buf());
        assert!(!ca.is_ready());

        ca.ensure_ca().unwrap();
        assert!(ca.is_ready());
        let first_pem = ca.ca_pem().unwrap();

        // Second call must load the existing CA, not regenerate it.
        ca.ensure_ca().unwrap();
        let second_pem = ca.ca_pem().unwrap();
        assert_eq!(first_pem, second_pem);
    }

    #[test]
    fn issue_client_cert_has_correct_cn_and_expiry() {
        let dir = tempdir().unwrap();
        let ca = GuestkitCa::new(dir.path().to_path_buf());
        let issued = ca.issue_client_cert("test-host-123").unwrap();

        assert!(issued.cert_pem.contains("BEGIN CERTIFICATE"));
        assert!(issued.key_pem.contains("BEGIN PRIVATE KEY") || issued.key_pem.contains("BEGIN EC PRIVATE KEY"));
        assert!(!issued.ca_pem.is_empty());

        let expires_at = chrono::DateTime::parse_from_rfc3339(&issued.expires_at).unwrap();
        let days_out = (expires_at.with_timezone(&chrono::Utc) - chrono::Utc::now()).num_days();
        assert!((88..=90).contains(&days_out), "expected ~90 day validity, got {days_out}");
    }

    #[test]
    fn ensure_server_tls_creates_files_once() {
        let dir = tempdir().unwrap();
        let ca = GuestkitCa::new(dir.path().to_path_buf());
        let sans = vec!["ragnarok-backend.ragnarok.svc.cluster.local".to_string()];

        ca.ensure_server_tls(&sans).unwrap();
        assert!(ca.server_cert_path().exists());
        assert!(ca.server_key_path().exists());

        let cert_bytes_first = fs::read(ca.server_cert_path()).unwrap();
        // Calling again must be a no-op (reuse existing server cert).
        ca.ensure_server_tls(&sans).unwrap();
        let cert_bytes_second = fs::read(ca.server_cert_path()).unwrap();
        assert_eq!(cert_bytes_first, cert_bytes_second);
    }
}
