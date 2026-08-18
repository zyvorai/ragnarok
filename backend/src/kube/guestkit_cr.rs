// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! `VMGuestAgent` custom resource: a hand-authored CRD (none ships with GuestKit)
//! patched directly from the push routes on every heartbeat/report -- no reconcile
//! loop, since state only ever changes in response to an inbound push.

use kube::api::{ListParams, Patch, PatchParams, PostParams};
use kube::{Api, Client, CustomResource};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Minimal, locally-defined mirror of `k8s.io/apimachinery`'s `LabelSelector` -- the real
/// `k8s_openapi` type doesn't implement `schemars::JsonSchema`, which `#[derive(CustomResource)]`
/// requires on every spec field. Same wire shape, so it deserializes CRs written with a normal
/// Kubernetes `selector:` block unchanged.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct LabelSelector {
    #[serde(
        default,
        rename = "matchLabels",
        skip_serializing_if = "Option::is_none"
    )]
    pub match_labels: Option<BTreeMap<String, String>>,
    #[serde(
        default,
        rename = "matchExpressions",
        skip_serializing_if = "Option::is_none"
    )]
    pub match_expressions: Option<Vec<LabelSelectorRequirement>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LabelSelectorRequirement {
    pub key: String,
    pub operator: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "guestkit.ragnarok.zyvor.dev",
    version = "v1alpha1",
    kind = "VMGuestAgent",
    namespaced,
    status = "VMGuestAgentStatus",
    shortname = "vmga"
)]
#[serde(rename_all = "camelCase")]
pub struct VMGuestAgentSpec {
    pub vm_name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct VMGuestAgentStatus {
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub connected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heartbeat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest_health: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_score: Option<f64>,
    #[serde(default)]
    pub failed_units: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub systemd_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration_ready: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_reboot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fs_frozen: Option<bool>,
}

/// CR name convention: `{vm_name}-guestkit`.
pub fn cr_name(vm_name: &str) -> String {
    format!("{vm_name}-guestkit")
}

/// Create the CR if it doesn't exist yet, then merge-patch its status subresource.
/// Best-effort: logs and returns on failure (e.g. CRD not installed) rather than
/// failing the caller's heartbeat/report request.
pub async fn ensure_and_patch_status(
    client: Client,
    namespace: &str,
    vm_name: &str,
    status_patch: serde_json::Value,
) {
    let name = cr_name(vm_name);
    let api: Api<VMGuestAgent> = Api::namespaced(client, namespace);

    if api.get(&name).await.is_err() {
        let cr = VMGuestAgent::new(
            &name,
            VMGuestAgentSpec {
                vm_name: vm_name.to_string(),
            },
        );
        if let Err(e) = api.create(&PostParams::default(), &cr).await {
            tracing::warn!(
                "guestkit: failed to create VMGuestAgent {}/{}: {}",
                namespace,
                name,
                e
            );
            return;
        }
    }

    let patch = serde_json::json!({ "status": status_patch });
    if let Err(e) = api
        .patch_status(&name, &PatchParams::apply("ragnarok"), &Patch::Merge(patch))
        .await
    {
        tracing::warn!(
            "guestkit: failed to patch VMGuestAgent status {}/{}: {}",
            namespace,
            name,
            e
        );
    }
}

// ── GuestActionPolicy: gates which remediation actions are allowed/approval-gated ──

#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "guestkit.ragnarok.zyvor.dev",
    version = "v1alpha1",
    kind = "GuestActionPolicy",
    shortname = "gap"
)]
#[serde(rename_all = "camelCase")]
pub struct GuestActionPolicySpec {
    #[serde(default)]
    pub allowed_actions: Vec<String>,
    #[serde(default)]
    pub restart_unit_allowlist: Vec<String>,
    #[serde(default)]
    pub require_approval: bool,
    #[serde(default)]
    pub selector: Option<LabelSelector>,
}

#[derive(Debug, Clone)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub requires_approval: bool,
    pub reason: Option<String>,
}

/// A label selector with no `matchLabels`/`matchExpressions` at all -- including a
/// `selector: {}` in the CR, or the field omitted entirely -- matches every VM, mirroring
/// standard Kubernetes empty-selector semantics (both shipped GuestKit example policies
/// rely on exactly this to apply cluster-wide).
fn selector_matches(selector: &Option<LabelSelector>, labels: &BTreeMap<String, String>) -> bool {
    let Some(sel) = selector else { return true };
    let match_labels_ok = sel
        .match_labels
        .as_ref()
        .map(|ml| ml.iter().all(|(k, v)| labels.get(k) == Some(v)))
        .unwrap_or(true);
    if !match_labels_ok {
        return false;
    }
    sel.match_expressions
        .as_ref()
        .map(|exprs| {
            exprs.iter().all(|expr| {
                let present = labels.get(&expr.key);
                match expr.operator.as_str() {
                    "In" => present
                        .map(|v| expr.values.as_ref().is_some_and(|vals| vals.contains(v)))
                        .unwrap_or(false),
                    "NotIn" => present
                        .map(|v| !expr.values.as_ref().is_some_and(|vals| vals.contains(v)))
                        .unwrap_or(true),
                    "Exists" => present.is_some(),
                    "DoesNotExist" => present.is_none(),
                    _ => true,
                }
            })
        })
        .unwrap_or(true)
}

/// Evaluate all `GuestActionPolicy` CRs against a VM's labels for a given action (and, for
/// `restart_unit`, the target unit name). No policies matching the VM at all is treated as
/// open/ungated -- matches the behavior before any policies exist. When one or more policies
/// match, the action must be permitted by all of them (deny wins): present in the union of
/// `allowedActions`, and -- for restart_unit -- either no matching policy restricts units at
/// all, or the unit is in the intersection of every non-empty `restartUnitAllowlist`.
/// `requireApproval` is most-restrictive-wins: true if any matching policy sets it.
pub async fn evaluate_policy(
    client: Client,
    vm_labels: &BTreeMap<String, String>,
    action: &str,
    unit_name: Option<&str>,
) -> PolicyDecision {
    let api: Api<GuestActionPolicy> = Api::all(client);
    let policies = match api.list(&ListParams::default()).await {
        Ok(list) => list.items,
        Err(e) => {
            tracing::warn!("guestkit: failed to list GuestActionPolicy: {e}");
            return PolicyDecision {
                allowed: true,
                requires_approval: false,
                reason: None,
            };
        }
    };

    let matching: Vec<_> = policies
        .iter()
        .filter(|p| selector_matches(&p.spec.selector, vm_labels))
        .collect();

    if matching.is_empty() {
        return PolicyDecision {
            allowed: true,
            requires_approval: false,
            reason: None,
        };
    }

    if !matching
        .iter()
        .any(|p| p.spec.allowed_actions.iter().any(|a| a == action))
    {
        return PolicyDecision {
            allowed: false,
            requires_approval: false,
            reason: Some(format!(
                "action '{action}' is not permitted by any matching GuestActionPolicy"
            )),
        };
    }

    if action == "restart_unit" {
        if let Some(unit) = unit_name {
            let restricting: Vec<_> = matching
                .iter()
                .filter(|p| !p.spec.restart_unit_allowlist.is_empty())
                .collect();
            if !restricting.is_empty()
                && !restricting
                    .iter()
                    .all(|p| p.spec.restart_unit_allowlist.iter().any(|u| u == unit))
            {
                return PolicyDecision {
                    allowed: false,
                    requires_approval: false,
                    reason: Some(format!(
                        "unit '{unit}' is not in the restart allowlist of a matching GuestActionPolicy"
                    )),
                };
            }
        }
    }

    let requires_approval = matching.iter().any(|p| p.spec.require_approval);
    PolicyDecision {
        allowed: true,
        requires_approval,
        reason: None,
    }
}
