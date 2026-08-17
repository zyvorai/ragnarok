// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Automated trust enforcement — quarantine and secret revoke (production).

use super::attestation::{AttestationService, AttestationVerdict};
use super::secrets::{SecretBroker, SecretBrokerProvider};
use super::trust_evaluate::{
    evaluate_trust, TrustAction, TrustEvaluateRequest, TrustEvaluateResult,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineRecord {
    pub vm_id: String,
    pub action: String,
    pub reason: String,
    pub enforced_at: String,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct QuarantineFile {
    workloads: HashMap<String, QuarantineRecord>,
}

#[derive(Clone)]
pub struct QuarantineStore {
    path: PathBuf,
    inner: Arc<Mutex<QuarantineFile>>,
}

impl QuarantineStore {
    pub fn load(state_dir: &Path) -> Self {
        let path = state_dir.join("trust-quarantine.json");
        let inner = if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            QuarantineFile::default()
        };
        Self {
            path,
            inner: Arc::new(Mutex::new(inner)),
        }
    }

    fn persist(&self) -> anyhow::Result<()> {
        let data = self.inner.lock().unwrap().clone();
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&data)?)?;
        std::fs::rename(tmp, &self.path)?;
        Ok(())
    }

    pub fn is_quarantined(&self, vm_id: &str) -> bool {
        self.inner.lock().unwrap().workloads.contains_key(vm_id)
    }

    pub fn list(&self) -> Vec<QuarantineRecord> {
        self.inner
            .lock()
            .unwrap()
            .workloads
            .values()
            .cloned()
            .collect()
    }

    pub fn record(&self, vm_id: &str, action: &str, reason: &str) -> anyhow::Result<()> {
        let rec = QuarantineRecord {
            vm_id: vm_id.to_string(),
            action: action.to_string(),
            reason: reason.to_string(),
            enforced_at: chrono::Utc::now().to_rfc3339(),
        };
        self.inner
            .lock()
            .unwrap()
            .workloads
            .insert(vm_id.to_string(), rec);
        self.persist()
    }

    pub fn clear(&self, vm_id: &str) -> bool {
        let removed = self.inner.lock().unwrap().workloads.remove(vm_id).is_some();
        let _ = self.persist();
        removed
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustEnforceResult {
    pub evaluation: TrustEvaluateResult,
    pub enforced: bool,
    pub quarantined: bool,
    pub secrets_revoked: u32,
    pub message: String,
}

pub fn enforcement_enabled() -> bool {
    std::env::var("RAGNAROK_TRUST_ENFORCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn enforce_trust(
    req: &TrustEvaluateRequest,
    force: bool,
) -> anyhow::Result<TrustEnforceResult> {
    let evaluation = evaluate_trust(req);
    let mut enforced = false;
    let mut quarantined = false;
    let mut secrets_revoked = 0u32;
    let mut message = evaluation.summary.clone();

    let should_enforce = (enforcement_enabled() || force)
        && matches!(
            evaluation.action,
            TrustAction::AdvisoryQuarantine | TrustAction::AdvisoryRevoke
        );

    if should_enforce {
        let store = QuarantineStore::load(&crate::confidential::data_dir());
        let att = std::sync::Arc::new(AttestationService::new(crate::confidential::data_dir()));
        let broker = SecretBroker::new(att.clone(), &crate::confidential::data_dir());

        let action_label = match evaluation.action {
            TrustAction::AdvisoryRevoke => "revoke",
            _ => "quarantine",
        };

        store.record(&req.vm_id, action_label, &evaluation.summary)?;
        quarantined = true;
        enforced = true;

        broker.on_attestation_failure(&req.vm_id, AttestationVerdict::Fail);
        secrets_revoked = broker.revoke_for_vm(&req.vm_id) as u32;

        message = format!(
            "Enforced {action_label} on {} — {} secret release(s) revoked",
            req.vm_id, secrets_revoked
        );
    }

    Ok(TrustEnforceResult {
        evaluation,
        enforced,
        quarantined,
        secrets_revoked,
        message,
    })
}

pub fn enforce_on_attestation_failure(vm_id: &str) {
    if !enforcement_enabled() {
        return;
    }
    let store = QuarantineStore::load(&crate::confidential::data_dir());
    let _ = store.record(vm_id, "revoke", "attestation failure");
    let att = std::sync::Arc::new(AttestationService::new(crate::confidential::data_dir()));
    let broker = SecretBroker::new(att, &crate::confidential::data_dir());
    broker.on_attestation_failure(vm_id, AttestationVerdict::Fail);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarantine_store_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ragnarok-q-{}", uuid_simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = QuarantineStore::load(&dir);
        store.record("vm-1", "quarantine", "test").unwrap();
        assert!(store.is_quarantined("vm-1"));
        store.clear("vm-1");
        assert!(!store.is_quarantined("vm-1"));
    }

    fn uuid_simple() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        format!(
            "{:x}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    }
}
