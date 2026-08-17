// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! K12 — Kata init-data and agent policy annotation wizard.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const CRIO_CONTAINER_TYPE_KEY: &str = "io.kubernetes.cri-o.ContainerType";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KataInitDataRequest {
    /// Rego policy, JSON policy, or plain-text agent rules.
    pub policy: String,
    #[serde(default)]
    pub workload_name: Option<String>,
    #[serde(default)]
    pub hypervisor_vcpus: Option<u32>,
    #[serde(default)]
    pub hypervisor_memory_mb: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KataInitDataResult {
    pub valid: bool,
    pub violations: Vec<String>,
    pub annotations: BTreeMap<String, String>,
    pub policy_hash: String,
    pub init_data_preview: String,
}

fn policy_hash(policy: &str) -> String {
    let digest = Sha256::digest(policy.as_bytes());
    format!("sha256:{:x}", digest)
}

fn validate_policy(policy: &str) -> (bool, Vec<String>) {
    let trimmed = policy.trim();
    if trimmed.is_empty() {
        return (false, vec!["policy must not be empty".into()]);
    }

    let mut violations = Vec::new();

    if trimmed.starts_with('{') {
        if serde_json::from_str::<serde_json::Value>(trimmed).is_err() {
            violations.push("policy JSON is malformed".into());
        }
    } else if trimmed.contains("package ")
        && !trimmed.contains("allow")
        && !trimmed.contains("deny")
    {
        violations.push("Rego policy should define allow or deny rules".into());
    }

    if trimmed.to_lowercase().contains("privileged: true") {
        violations.push("policy must not grant privileged containers".into());
    }

    (violations.is_empty(), violations)
}

pub fn validate_init_data(req: &KataInitDataRequest) -> KataInitDataResult {
    let (valid, violations) = validate_policy(&req.policy);
    let hash = policy_hash(&req.policy);
    let annotations = if valid {
        generate_annotations(req, &hash)
    } else {
        BTreeMap::new()
    };
    let init_data_preview = if valid {
        build_init_data_preview(req, &hash)
    } else {
        String::new()
    };

    KataInitDataResult {
        valid,
        violations,
        annotations,
        policy_hash: hash,
        init_data_preview,
    }
}

pub fn generate_init_data(req: &KataInitDataRequest) -> Result<KataInitDataResult, String> {
    let result = validate_init_data(req);
    if result.valid {
        Ok(result)
    } else {
        Err(result.violations.join("; "))
    }
}

fn generate_annotations(req: &KataInitDataRequest, hash: &str) -> BTreeMap<String, String> {
    let mut ann = BTreeMap::new();
    ann.insert(CRIO_CONTAINER_TYPE_KEY.into(), "sandbox".into());
    ann.insert(
        "io.katacontainers.config.agent.policy".into(),
        req.policy.trim().into(),
    );
    ann.insert(
        "io.katacontainers.config.agent.policy_hash".into(),
        hash.into(),
    );
    if let Some(v) = req.hypervisor_vcpus {
        ann.insert(
            "io.katacontainers.config.hypervisor.default_vcpus".into(),
            v.to_string(),
        );
    }
    if let Some(m) = req.hypervisor_memory_mb {
        ann.insert(
            "io.katacontainers.config.hypervisor.default_memory".into(),
            m.to_string(),
        );
    }
    if let Some(name) = &req.workload_name {
        ann.insert(
            "io.katacontainers.config.workload.name".into(),
            name.clone(),
        );
    }
    ann
}

fn build_init_data_preview(req: &KataInitDataRequest, hash: &str) -> String {
    serde_json::json!({
        "kind": "kata-init-data",
        "policyHash": hash,
        "workloadName": req.workload_name,
        "agentPolicyBytes": req.policy.trim().len(),
        "hypervisor": {
            "defaultVcpus": req.hypervisor_vcpus.unwrap_or(2),
            "defaultMemoryMb": req.hypervisor_memory_mb.unwrap_or(2048),
        },
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_json_policy_generates_annotations() {
        let req = KataInitDataRequest {
            policy: r#"{"require":["attestation"]}"#.into(),
            workload_name: Some("demo".into()),
            hypervisor_vcpus: Some(2),
            hypervisor_memory_mb: Some(4096),
        };
        let res = validate_init_data(&req);
        assert!(res.valid);
        assert!(res
            .annotations
            .contains_key("io.katacontainers.config.agent.policy_hash"));
    }

    #[test]
    fn empty_policy_invalid() {
        let req = KataInitDataRequest {
            policy: "  ".into(),
            workload_name: None,
            hypervisor_vcpus: None,
            hypervisor_memory_mb: None,
        };
        let res = validate_init_data(&req);
        assert!(!res.valid);
    }
}
