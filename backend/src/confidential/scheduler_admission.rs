// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Scheduler / admission helper — enforces placement requirements from security profiles.

use serde::{Deserialize, Serialize};

use super::runtime_pool::{list_runtime_pools, pool_for_profile, RuntimePoolEntry};
use super::security_profile::resolve_profile;
use crate::confidential::cluster_tee::{node_has_label_true, LABEL_SEV, LABEL_SNP, LABEL_TDX};
use crate::error::{AppError, Result};
use k8s_openapi::api::core::v1::Node;
use kube::Client;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulerAdmitRequest {
    pub security_profile: Option<String>,
    pub runtime_pool_ref: Option<String>,
    pub namespace: Option<String>,
    pub node_name: Option<String>,
    pub placement_require: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulerAdmitResponse {
    pub allowed: bool,
    pub reasons: Vec<String>,
    pub resolved_profile: Option<String>,
    pub runtime_pool_ref: Option<String>,
}

pub async fn evaluate_admission(
    client: Option<Client>,
    req: &SchedulerAdmitRequest,
    trust_domains: Option<&[super::governance::TrustDomain]>,
) -> Result<SchedulerAdmitResponse> {
    let pools = list_runtime_pools(client.clone()).await;
    let (profile, pool_name, requirements) = resolve_request(req, &pools)?;
    let mut reasons = Vec::new();

    if let Some(ref pname) = pool_name {
        if let Some(pool) = pools.iter().find(|p| p.spec.name == *pname) {
            if let Err(e) = super::sovereign::enforce_pool_region(&pool.spec) {
                reasons.push(e);
                return Ok(SchedulerAdmitResponse {
                    allowed: false,
                    reasons,
                    resolved_profile: profile,
                    runtime_pool_ref: pool_name,
                });
            }
        }
        if let (Some(ns), Some(domains)) = (req.namespace.as_deref(), trust_domains) {
            if let Err(e) = super::governance::validate_pool_for_namespace(domains, ns, pname) {
                reasons.push(e);
                return Ok(SchedulerAdmitResponse {
                    allowed: false,
                    reasons,
                    resolved_profile: profile,
                    runtime_pool_ref: pool_name,
                });
            }
        }
    }

    if requirements.is_empty() {
        return Ok(SchedulerAdmitResponse {
            allowed: true,
            reasons,
            resolved_profile: profile,
            runtime_pool_ref: pool_name,
        });
    }

    let Some(node_name) = req.node_name.as_deref() else {
        return Ok(SchedulerAdmitResponse {
            allowed: true,
            reasons: vec!["No node specified — advisory pass".into()],
            resolved_profile: profile,
            runtime_pool_ref: pool_name,
        });
    };

    let Some(ref c) = client else {
        reasons.push("No cluster client — cannot verify node labels".into());
        return Ok(SchedulerAdmitResponse {
            allowed: true,
            reasons,
            resolved_profile: profile,
            runtime_pool_ref: pool_name,
        });
    };

    let node = fetch_node(c, node_name).await?;
    let allowed = check_node_requirements(&node, &requirements, &mut reasons);

    Ok(SchedulerAdmitResponse {
        allowed,
        reasons,
        resolved_profile: profile,
        runtime_pool_ref: pool_name,
    })
}

fn resolve_request(
    req: &SchedulerAdmitRequest,
    pools: &[RuntimePoolEntry],
) -> Result<(Option<String>, Option<String>, Vec<String>)> {
    if let Some(ref pool_ref) = req.runtime_pool_ref {
        let pool = pools
            .iter()
            .find(|p| p.spec.name == *pool_ref)
            .ok_or_else(|| {
                AppError::ValidationError(format!("Unknown runtime pool '{pool_ref}'"))
            })?;
        let mut reqs = req
            .placement_require
            .clone()
            .unwrap_or_else(|| vec!["confidential".into()]);
        if pool.spec.gpu && !reqs.iter().any(|r| r == "gpu") {
            reqs.push("gpu".into());
        }
        return Ok((None, Some(pool_ref.clone()), reqs));
    }
    if let Some(ref profile) = req.security_profile {
        let pool = pool_for_profile(pools, profile).ok_or_else(|| {
            AppError::ValidationError(format!("No runtime pool for profile '{profile}'"))
        })?;
        let resolved = resolve_profile(profile, pool).ok_or_else(|| {
            AppError::ValidationError(format!("Unknown security profile '{profile}'"))
        })?;
        return Ok((
            Some(profile.clone()),
            Some(resolved.runtime_pool_ref),
            resolved.placement_require,
        ));
    }
    Ok((None, None, vec![]))
}

async fn fetch_node(client: &Client, name: &str) -> Result<Node> {
    use kube::api::Api;
    let api: Api<Node> = Api::all(client.clone());
    api.get(name)
        .await
        .map_err(|e| AppError::ValidationError(format!("Node '{name}': {e}")))
}

/// Kubernetes ValidatingWebhook AdmissionReview handler (fail-closed when labels require placement).
pub async fn handle_k8s_admission_review(
    client: Option<Client>,
    body: serde_json::Value,
    trust_domains: Option<&[super::governance::TrustDomain]>,
) -> Result<serde_json::Value> {
    let request = body
        .get("request")
        .ok_or_else(|| AppError::ValidationError("missing admission request".into()))?;
    let uid = request
        .get("uid")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let pod = request
        .get("object")
        .ok_or_else(|| AppError::ValidationError("missing pod object".into()))?;
    let labels = pod
        .get("metadata")
        .and_then(|m| m.get("labels"))
        .and_then(|l| l.as_object());

    let pool_ref = labels
        .and_then(|l| l.get("ragnarok.zyvor.dev/runtime-pool"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let profile = labels
        .and_then(|l| l.get("ragnarok.zyvor.dev/security-profile"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let namespace = pod
        .get("metadata")
        .and_then(|m| m.get("namespace"))
        .and_then(|v| v.as_str())
        .map(String::from);

    if pool_ref.is_none() && profile.is_none() {
        return Ok(allow_review(&uid, "No confidential placement labels"));
    }

    let node_name = pod
        .get("spec")
        .and_then(|s| s.get("nodeName"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let req = SchedulerAdmitRequest {
        security_profile: profile,
        runtime_pool_ref: pool_ref,
        namespace,
        node_name,
        placement_require: None,
    };
    let eval = evaluate_admission(client, &req, trust_domains).await?;
    if eval.allowed {
        Ok(allow_review(&uid, &eval.reasons.join("; ")))
    } else {
        Ok(deny_review(&uid, &eval.reasons.join("; ")))
    }
}

fn allow_review(uid: &str, message: &str) -> serde_json::Value {
    admission_response(uid, true, message)
}

fn deny_review(uid: &str, message: &str) -> serde_json::Value {
    admission_response(uid, false, message)
}

fn admission_response(uid: &str, allowed: bool, message: &str) -> serde_json::Value {
    serde_json::json!({
        "apiVersion": "admission.k8s.io/v1",
        "kind": "AdmissionReview",
        "response": {
            "uid": uid,
            "allowed": allowed,
            "status": { "message": message }
        }
    })
}

fn check_node_requirements(
    node: &Node,
    requirements: &[String],
    reasons: &mut Vec<String>,
) -> bool {
    let mut ok = true;
    for req in requirements {
        let labels = node.metadata.labels.as_ref();
        let pass = match req.as_str() {
            "confidential" => {
                node_has_label_true(labels, LABEL_SNP)
                    || node_has_label_true(labels, LABEL_SEV)
                    || node_has_label_true(labels, LABEL_TDX)
            }
            "secureBoot" | "measuredBoot" => {
                node_has_label_true(labels, LABEL_SNP) || node_has_label_true(labels, LABEL_TDX)
            }
            "gpu" => node_has_label_true(labels, "nvidia.com/gpu.present"),
            other => {
                reasons.push(format!("Unknown placement requirement '{other}' — skipped"));
                true
            }
        };
        if !pass {
            ok = false;
            reasons.push(format!("Node failed requirement: {req}"));
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confidential::runtime_pool::RuntimePoolStatus;

    fn node_with_labels(labels: &[(&str, &str)]) -> Node {
        let mut map = std::collections::BTreeMap::new();
        for (k, v) in labels {
            map.insert((*k).to_string(), (*v).to_string());
        }
        Node {
            metadata: k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta {
                labels: Some(map),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn pool_entry(name: &str, gpu: bool, profiles: &[&str]) -> RuntimePoolEntry {
        RuntimePoolEntry {
            spec: super::super::runtime_pool::RuntimePoolSpec {
                name: name.into(),
                display_name: name.into(),
                tee: "sev-snp".into(),
                runtime_class: "kata-clh-snp".into(),
                workload_kind: "both".into(),
                region: None,
                tenant_refs: vec![],
                gpu,
                firmware_policy: "measured-boot".into(),
                security_profiles: profiles.iter().map(|s| s.to_string()).collect(),
                node_selector: Default::default(),
            },
            status: RuntimePoolStatus {
                phase: "Ready".into(),
                node_count: 1,
                ready_nodes: 1,
                message: None,
                nodes: vec![],
            },
            source: "builtin".into(),
        }
    }

    #[test]
    fn check_node_requirements_passes_when_labels_present() {
        let node = node_with_labels(&[(LABEL_SNP, "true")]);
        let mut reasons = Vec::new();
        assert!(check_node_requirements(
            &node,
            &["confidential".to_string()],
            &mut reasons
        ));
        assert!(reasons.is_empty());
    }

    #[test]
    fn check_node_requirements_fails_without_labels() {
        let node = node_with_labels(&[]);
        let mut reasons = Vec::new();
        assert!(!check_node_requirements(
            &node,
            &["confidential".to_string()],
            &mut reasons
        ));
        assert_eq!(reasons.len(), 1);
    }

    #[test]
    fn check_node_requirements_unknown_requirement_is_advisory_pass() {
        let node = node_with_labels(&[]);
        let mut reasons = Vec::new();
        assert!(check_node_requirements(
            &node,
            &["made-up-req".to_string()],
            &mut reasons
        ));
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].contains("Unknown placement requirement"));
    }

    #[test]
    fn resolve_request_by_pool_ref_adds_gpu_requirement() {
        let pools = vec![pool_entry("pool-gpu", true, &["sovereign-high"])];
        let req = SchedulerAdmitRequest {
            security_profile: None,
            runtime_pool_ref: Some("pool-gpu".into()),
            namespace: None,
            node_name: None,
            placement_require: None,
        };
        let (profile, pool_ref, reqs) = resolve_request(&req, &pools).unwrap();
        assert!(profile.is_none());
        assert_eq!(pool_ref, Some("pool-gpu".to_string()));
        assert!(reqs.contains(&"gpu".to_string()));
        assert!(reqs.contains(&"confidential".to_string()));
    }

    #[test]
    fn resolve_request_unknown_pool_ref_errors() {
        let pools = vec![pool_entry("pool-a", false, &["sandbox"])];
        let req = SchedulerAdmitRequest {
            security_profile: None,
            runtime_pool_ref: Some("does-not-exist".into()),
            namespace: None,
            node_name: None,
            placement_require: None,
        };
        assert!(resolve_request(&req, &pools).is_err());
    }

    #[test]
    fn resolve_request_with_no_selectors_is_a_noop() {
        let req = SchedulerAdmitRequest {
            security_profile: None,
            runtime_pool_ref: None,
            namespace: None,
            node_name: None,
            placement_require: None,
        };
        let (profile, pool_ref, reqs) = resolve_request(&req, &[]).unwrap();
        assert!(profile.is_none());
        assert!(pool_ref.is_none());
        assert!(reqs.is_empty());
    }
}
