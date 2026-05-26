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
) -> Result<SchedulerAdmitResponse> {
    let pools = list_runtime_pools(client.clone()).await;
    let (profile, pool_name, requirements) = resolve_request(req, &pools)?;
    let mut reasons = Vec::new();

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
        pools
            .iter()
            .find(|p| p.spec.name == *pool_ref)
            .ok_or_else(|| AppError::ValidationError(format!("Unknown runtime pool '{pool_ref}'")))?;
        let reqs = req
            .placement_require
            .clone()
            .unwrap_or_else(|| vec!["confidential".into()]);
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

fn check_node_requirements(node: &Node, requirements: &[String], reasons: &mut Vec<String>) -> bool {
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
