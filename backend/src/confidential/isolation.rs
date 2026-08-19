// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Tenant isolation policy engine for confidential VMs.

use super::models::ConfidentialVmSpec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolationPolicy {
    pub one_confidential_vm_per_numa: bool,
    pub require_encrypted_pvc: bool,
    pub require_vtpm: bool,
    pub anti_coresharing: bool,
    pub allowed_passthrough_devices: Vec<String>,
}

impl Default for IsolationPolicy {
    fn default() -> Self {
        Self {
            one_confidential_vm_per_numa: true,
            require_encrypted_pvc: true,
            require_vtpm: true,
            anti_coresharing: true,
            allowed_passthrough_devices: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolationVerdict {
    pub compliant: bool,
    pub violations: Vec<String>,
    pub node_taints: Vec<String>,
    pub scheduler_hints: HashMap<String, String>,
}

pub fn evaluate(conf: &ConfidentialVmSpec, policy: &IsolationPolicy) -> IsolationVerdict {
    let mut violations = Vec::new();
    let mut hints = HashMap::new();
    let mut taints = Vec::new();

    if !conf.enabled {
        return IsolationVerdict {
            compliant: true,
            violations,
            node_taints: taints,
            scheduler_hints: hints,
        };
    }

    if policy.require_vtpm && !conf.isolation.vtpm {
        violations.push("vTPM required by tenant policy but disabled in spec".into());
    }
    if policy.require_encrypted_pvc && !conf.isolation.encrypted_state {
        violations.push("encrypted state required but isolation.encryptedState is false".into());
    }
    if policy.one_confidential_vm_per_numa {
        hints.insert(
            "scheduler.alpha.kubernetes.io/confidential-numa".into(),
            "exclusive".into(),
        );
        taints.push("ragnarok.zyvor.dev/confidential=exclusive:NoSchedule".into());
    }
    if policy.anti_coresharing {
        hints.insert("cpu-manager-policy".into(), "static".into());
    }

    IsolationVerdict {
        compliant: violations.is_empty(),
        violations,
        node_taints: taints,
        scheduler_hints: hints,
    }
}

pub fn scheduler_annotations(conf: &ConfidentialVmSpec) -> HashMap<String, String> {
    let mut ann = HashMap::new();
    if !conf.enabled {
        return ann;
    }
    let verdict = evaluate(conf, &IsolationPolicy::default());
    for (k, v) in verdict.scheduler_hints {
        ann.insert(k, v);
    }
    if conf.isolation.encrypted_state {
        ann.insert("ragnarok.zyvor.dev/encrypted-pvc".into(), "required".into());
    }
    ann
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_spec_is_always_compliant() {
        let conf = ConfidentialVmSpec {
            enabled: false,
            ..Default::default()
        };
        let verdict = evaluate(&conf, &IsolationPolicy::default());
        assert!(verdict.compliant);
        assert!(verdict.violations.is_empty());
    }

    #[test]
    fn missing_vtpm_or_encrypted_state_is_a_violation() {
        let mut conf = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };
        conf.isolation.vtpm = false;
        conf.isolation.encrypted_state = false;

        let verdict = evaluate(&conf, &IsolationPolicy::default());
        assert!(!verdict.compliant);
        assert_eq!(verdict.violations.len(), 2);
    }

    #[test]
    fn compliant_spec_still_gets_numa_and_cpu_hints() {
        let conf = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };
        let verdict = evaluate(&conf, &IsolationPolicy::default());
        assert!(verdict.compliant);
        assert!(!verdict.node_taints.is_empty());
        assert_eq!(
            verdict.scheduler_hints.get("cpu-manager-policy"),
            Some(&"static".to_string())
        );
    }

    #[test]
    fn scheduler_annotations_include_encrypted_pvc_when_required() {
        let conf = ConfidentialVmSpec {
            enabled: true,
            ..Default::default()
        };
        let ann = scheduler_annotations(&conf);
        assert_eq!(
            ann.get("ragnarok.zyvor.dev/encrypted-pvc"),
            Some(&"required".to_string())
        );

        let disabled = ConfidentialVmSpec {
            enabled: false,
            ..Default::default()
        };
        assert!(scheduler_annotations(&disabled).is_empty());
    }
}
