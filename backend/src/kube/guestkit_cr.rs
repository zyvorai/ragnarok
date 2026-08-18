// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! `VMGuestAgent` custom resource: a hand-authored CRD (none ships with GuestKit)
//! patched directly from the push routes on every heartbeat/report -- no reconcile
//! loop, since state only ever changes in response to an inbound push.

use kube::api::{Patch, PatchParams, PostParams};
use kube::{Api, Client, CustomResource};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
