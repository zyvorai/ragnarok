// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phase 81 — OPA/Rego validation (remote OPA or local deny-rule evaluator).

use reqwest::Client;
use serde_json::{json, Value};

use crate::error::{AppError, Result};

pub async fn validate_policy(policy: &str, input: &Value) -> Result<Value> {
    if let Some(url) = std::env::var("RAGNAROK_OPA_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        return validate_via_opa(&url, policy, input).await;
    }
    Ok(local_validate(policy, input))
}

async fn validate_via_opa(base: &str, policy: &str, input: &Value) -> Result<Value> {
    let client = Client::new();
    let compile_url = format!("{}/v1/policies/ragnarok", base.trim_end_matches('/'));
    let _ = client
        .put(&compile_url)
        .header("Content-Type", "text/plain")
        .body(policy.to_string())
        .send()
        .await;

    let eval_url = format!("{}/v1/data/ragnarok/allow", base.trim_end_matches('/'));
    let resp = client
        .post(&eval_url)
        .json(&json!({ "input": input }))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("OPA request failed: {e}")))?;

    if !resp.status().is_success() {
        return Ok(json!({
            "allowed": local_validate(policy, input).get("allowed").cloned().unwrap_or(json!(false)),
            "engine": "opa-fallback-local",
            "opaStatus": resp.status().as_u16(),
        }));
    }

    let body: Value = resp.json().await.unwrap_or(json!({}));
    let allowed = body
        .get("result")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    Ok(json!({
        "allowed": allowed,
        "engine": "opa",
        "result": body.get("result"),
    }))
}

fn local_validate(policy: &str, input: &Value) -> Value {
    let confidential = input
        .get("confidential")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let namespace = input
        .get("namespace")
        .and_then(|v| v.as_str())
        .unwrap_or("default");

    let mut violations = Vec::new();
    for line in policy.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("deny[msg]") || trimmed.contains("deny[msg]") {
            if trimmed.contains("not input.confidential") && !confidential {
                violations.push("confidential workload required".to_string());
            }
            if trimmed.contains("input.namespace == \"kube-system\"") && namespace == "kube-system"
            {
                violations.push("kube-system namespace blocked".to_string());
            }
        }
        if trimmed.contains("package ragnarok") {
            continue;
        }
    }

    if policy.contains("deny[msg]") && policy.contains("not input.confidential") && !confidential {
        violations.push("policy requires input.confidential=true".to_string());
    }

    let allowed = violations.is_empty();
    json!({
        "allowed": allowed,
        "engine": "rego-local",
        "violations": violations,
    })
}
