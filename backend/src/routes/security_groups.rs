// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Security-group CRUD, VM attach/detach, and VM exposure (NodePort/LoadBalancer) routes.
//! See `services::security_group_service` (DB CRUD), `kube::security_group_policy` (pure
//! NetworkPolicy/CiliumNetworkPolicy builders), and `services::exposure_service` (Service
//! provisioning) for the layers this file wires together.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use k8s_openapi::api::networking::v1::{NetworkPolicy, NetworkPolicySpec};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::{LabelSelector, ObjectMeta};
use kube::api::{Api, DeleteParams, Patch, PatchParams, PostParams};
use kube::Client;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::kube::{create_client, security_group_policy, virt};
use crate::middleware::cluster::ClusterContext;
use crate::models::VmExposureSpec;
use crate::routes::network_policies::cilium_api;
use crate::routes::{
    cluster_opt, enforce_namespace_access, namespace_scope_from_query, parse_vm_id_for_claims,
};
use crate::services::auth_service::Claims;
use crate::services::exposure_service::VmExposureStatus;
use crate::services::security_group_service::{
    CreateRuleRequest, CreateSecurityGroupRequest, SecurityGroup, SecurityGroupRule,
};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct SecurityGroupQuery {
    pub namespace: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteQuery {
    #[serde(default)]
    pub force: bool,
}

async fn resolve_list_namespaces(
    state: &AppState,
    claims: &Claims,
    q_ns: Option<&str>,
) -> Result<Option<Vec<String>>, AppError> {
    if let Some(ns) = q_ns {
        enforce_namespace_access(
            ns,
            &state.config.default_namespace,
            &claims.role,
            &claims.allowed_namespaces,
        )?;
        return Ok(Some(vec![ns.to_string()]));
    }
    let scope = namespace_scope_from_query(claims, &state.config.default_namespace, None)?;
    match scope {
        crate::namespace_scope::NamespaceScope::ClusterWide => Ok(None),
        crate::namespace_scope::NamespaceScope::Namespaces(ns) => Ok(Some(ns)),
    }
}

// ── Security group CRUD ────────────────────────────────────────────────────

pub async fn list_security_groups(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<SecurityGroupQuery>,
) -> Result<Json<Vec<SecurityGroup>>, AppError> {
    let namespaces = resolve_list_namespaces(&state, &claims, q.namespace.as_deref()).await?;
    let groups = match namespaces {
        None => state.security_group_service.list(None).await?,
        Some(ns_list) => {
            let mut out = Vec::new();
            for ns in ns_list {
                out.extend(state.security_group_service.list(Some(&ns)).await?);
            }
            out
        }
    };
    Ok(Json(groups))
}

pub async fn get_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<SecurityGroup>, AppError> {
    let group = state.security_group_service.get(&id).await?;
    enforce_namespace_access(
        &group.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    Ok(Json(group))
}

pub async fn create_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateSecurityGroupRequest>,
) -> Result<(StatusCode, Json<SecurityGroup>), AppError> {
    enforce_namespace_access(
        &req.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let group = state
        .security_group_service
        .create(req, &claims.username)
        .await?;
    Ok((StatusCode::CREATED, Json(group)))
}

pub async fn replace_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(req): Json<CreateSecurityGroupRequest>,
) -> Result<Json<SecurityGroup>, AppError> {
    let existing = state.security_group_service.get(&id).await?;
    enforce_namespace_access(
        &existing.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let group = state.security_group_service.replace(&id, req).await?;
    reconcile_all_attached_vms(&state, &group).await;
    Ok(Json(group))
}

pub async fn delete_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Query(q): Query<DeleteQuery>,
) -> Result<StatusCode, AppError> {
    let existing = state.security_group_service.get(&id).await?;
    enforce_namespace_access(
        &existing.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    state.security_group_service.delete(&id, q.force).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_rule(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
    Json(req): Json<CreateRuleRequest>,
) -> Result<(StatusCode, Json<SecurityGroupRule>), AppError> {
    let existing = state.security_group_service.get(&id).await?;
    enforce_namespace_access(
        &existing.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let rule = state.security_group_service.add_rule(&id, req).await?;
    let group = state.security_group_service.get(&id).await?;
    reconcile_all_attached_vms(&state, &group).await;
    Ok((StatusCode::CREATED, Json(rule)))
}

pub async fn delete_rule(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path((id, rule_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let existing = state.security_group_service.get(&id).await?;
    enforce_namespace_access(
        &existing.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    state.security_group_service.delete_rule(&id, &rule_id).await?;
    let group = state.security_group_service.get(&id).await?;
    reconcile_all_attached_vms(&state, &group).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
pub struct SecurityGroupCapabilities {
    /// Best-effort signal that the `NetworkPolicy` API is present and accepts objects --
    /// NOT proof the cluster's CNI actually enforces them at the packet level (no
    /// Kubernetes API exposes that; some CNIs silently ignore NetworkPolicy objects).
    pub network_policy_enforced: bool,
    /// Same caveat, for the `CiliumNetworkPolicy` CRD.
    pub cilium_enforced: bool,
}

pub async fn get_capabilities(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<SecurityGroupQuery>,
) -> Result<Json<SecurityGroupCapabilities>, AppError> {
    let ns = q
        .namespace
        .unwrap_or_else(|| state.config.default_namespace.clone());
    enforce_namespace_access(
        &ns,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    // An unreachable cluster means enforcement can't be relied on either way -- degrade to
    // `false`/`false` (the same answer as "cluster reachable but neither is installed")
    // rather than a hard error, since the whole point of this endpoint is "can the caller
    // trust that attaching a security group actually restricts traffic."
    let client = match create_client().await {
        Ok(c) => c,
        Err(e) => {
            tracing::debug!("Security group capability probe: no cluster client available: {e}");
            return Ok(Json(SecurityGroupCapabilities {
                network_policy_enforced: false,
                cilium_enforced: false,
            }));
        }
    };

    let probe = NetworkPolicy {
        metadata: ObjectMeta {
            name: Some("ragnarok-sg-capability-probe".to_string()),
            namespace: Some(ns.clone()),
            ..Default::default()
        },
        spec: Some(NetworkPolicySpec {
            pod_selector: Some(LabelSelector::default()),
            ..Default::default()
        }),
    };
    let np_api: Api<NetworkPolicy> = Api::namespaced(client.clone(), &ns);
    let pp = PostParams {
        dry_run: true,
        ..Default::default()
    };
    let network_policy_enforced = np_api.create(&pp, &probe).await.is_ok();

    let cilium_enforced = cilium_api(client, &ns)
        .list(&kube::api::ListParams::default().limit(1))
        .await
        .is_ok();

    Ok(Json(SecurityGroupCapabilities {
        network_policy_enforced,
        cilium_enforced,
    }))
}

// ── VM ↔ security group attach/detach ──────────────────────────────────────

pub async fn list_vm_security_groups(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<String>,
) -> Result<Json<Vec<SecurityGroup>>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let groups = state
        .security_group_service
        .list_for_vm(&namespace, &name)
        .await?;
    Ok(Json(groups))
}

#[derive(Debug, Deserialize)]
pub struct AttachSecurityGroupRequest {
    pub security_group_id: String,
}

/// Rebuilds and applies (or removes, if no groups remain) the VM's generated
/// NetworkPolicy/CiliumNetworkPolicy from its *current* full set of attached groups --
/// full-replace, not incremental, so DB state and cluster state can't drift apart. Errors are
/// logged, not propagated: a policy-materialization hiccup shouldn't turn an otherwise-successful
/// attach/detach into a failed request (mirrors the codebase's existing Cilium/MetalLB
/// probe-and-continue style).
async fn reconcile_security_group_policies(
    client: Client,
    state: &AppState,
    namespace: &str,
    vm_name: &str,
) {
    let vm = match virt::get_vm(client.clone(), namespace, vm_name).await {
        Ok(vm) => vm,
        Err(e) => {
            tracing::warn!("Failed to load VM {namespace}/{vm_name} for policy reconcile: {e}");
            return;
        }
    };
    let vm_uid = vm.metadata.uid.clone().unwrap_or_default();

    let groups = match state
        .security_group_service
        .list_for_vm(namespace, vm_name)
        .await
    {
        Ok(g) => g,
        Err(e) => {
            tracing::warn!("Failed to list security groups for {namespace}/{vm_name}: {e}");
            return;
        }
    };

    let name = security_group_policy::policy_name(vm_name);
    let np_api: Api<NetworkPolicy> = Api::namespaced(client.clone(), namespace);
    match security_group_policy::build_network_policy(vm_name, namespace, &vm_uid, &groups) {
        Some(np) => {
            if let Err(e) = np_api
                .patch(&name, &PatchParams::apply("ragnarok").force(), &Patch::Apply(&np))
                .await
            {
                tracing::warn!("Failed to apply NetworkPolicy for {namespace}/{vm_name}: {e}");
            }
        }
        None => {
            if let Err(e) = np_api.delete(&name, &DeleteParams::default()).await {
                if !matches!(&e, kube::Error::Api(ae) if ae.code == 404) {
                    tracing::warn!("Failed to remove NetworkPolicy for {namespace}/{vm_name}: {e}");
                }
            }
        }
    }

    let cnp_api = cilium_api(client, namespace);
    match security_group_policy::build_cilium_network_policy(vm_name, namespace, &vm_uid, &groups) {
        Some(cnp) => {
            if let Ok(obj) = serde_json::from_value::<kube::core::DynamicObject>(cnp) {
                if let Err(e) = cnp_api
                    .patch(&name, &PatchParams::apply("ragnarok").force(), &Patch::Apply(&obj))
                    .await
                {
                    tracing::debug!(
                        "CiliumNetworkPolicy apply skipped for {namespace}/{vm_name} (Cilium likely absent): {e}"
                    );
                }
            }
        }
        None => {
            let _ = cnp_api.delete(&name, &DeleteParams::default()).await;
        }
    }
}

/// Re-applies the generated policy for every VM currently attached to `group` -- used after a
/// group's rules change (replace/add-rule/delete-rule), since those edits affect every
/// attached VM's enforcement, not just one.
async fn reconcile_all_attached_vms(state: &AppState, group: &SecurityGroup) {
    let client = match create_client().await {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("Failed to get Kubernetes client for policy reconcile: {e}");
            return;
        }
    };
    let vms: Vec<(String, String)> = sqlx::query_as(
        "SELECT vm_namespace, vm_name FROM vm_security_groups WHERE security_group_id = ?",
    )
    .bind(&group.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (namespace, vm_name) in vms {
        reconcile_security_group_policies(client.clone(), state, &namespace, &vm_name).await;
    }
}

pub async fn attach_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(req): Json<AttachSecurityGroupRequest>,
) -> Result<StatusCode, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .security_group_service
        .attach_to_vm(&namespace, &name, &req.security_group_id)
        .await?;
    let client = state.cluster_manager.get_client(cluster_opt(&cluster)).await?;
    reconcile_security_group_policies(client, &state, &namespace, &name).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn detach_security_group(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path((id, sg_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .security_group_service
        .detach_from_vm(&namespace, &name, &sg_id)
        .await?;
    let client = state.cluster_manager.get_client(cluster_opt(&cluster)).await?;
    reconcile_security_group_policies(client, &state, &namespace, &name).await;
    Ok(StatusCode::NO_CONTENT)
}

// ── VM exposure ─────────────────────────────────────────────────────────────

pub async fn get_vm_exposure(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<Json<Option<VmExposureStatus>>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let status = state
        .exposure_service
        .get_exposure(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(Json(status))
}

pub async fn put_vm_exposure(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Json(spec): Json<VmExposureSpec>,
) -> Result<Json<VmExposureStatus>, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    let status = state
        .exposure_service
        .put_exposure(cluster_opt(&cluster), &namespace, &name, spec, &claims.username)
        .await?;
    Ok(Json(status))
}

pub async fn delete_vm_exposure(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let (namespace, name) = parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims)?;
    state
        .exposure_service
        .delete_exposure(cluster_opt(&cluster), &namespace, &name)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Called from `routes::vms::create_vm` right after a VM is created with `security_groups`
/// and/or `exposure` set, and from the attach/detach handlers above. Exposed so the
/// create-VM path can reuse the exact same materialization logic rather than a parallel copy.
pub(crate) async fn reconcile_after_vm_create(
    client: Client,
    state: &AppState,
    namespace: &str,
    vm_name: &str,
) {
    reconcile_security_group_policies(client, state, namespace, vm_name).await;
}
