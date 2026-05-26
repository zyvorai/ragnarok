// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Core `NetworkPolicy` CRUD, dry-run, shallow spec diff, and CiliumNetworkPolicy via dynamic API.
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use k8s_openapi::api::networking::v1::NetworkPolicy;
use kube::api::{
    Api, ApiResource, DeleteParams, DynamicObject, GroupVersionKind, ListParams, Patch, PatchParams,
    PostParams,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::kube::create_client;
use crate::routes::namespace_scope_from_query;
use crate::services::auth_service::Claims;
use crate::AppState;
use kube::Client;

#[derive(Debug, Deserialize)]
pub struct NetworkPolicyQuery {
    pub namespace: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NetworkPolicySummary {
    pub name: String,
    pub namespace: String,
    pub pod_selector: serde_json::Value,
    pub policy_types: Vec<String>,
}

fn default_ns(
    state: &AppState,
    claims: &Claims,
    q: &NetworkPolicyQuery,
) -> Result<String, AppError> {
    let scope = namespace_scope_from_query(
        claims,
        &state.config.default_namespace,
        q.namespace.as_deref(),
    )?;
    match scope {
        crate::namespace_scope::NamespaceScope::Namespaces(ns) if ns.len() == 1 => Ok(ns[0].clone()),
        _ => Ok(state.config.default_namespace.clone()),
    }
}

async fn namespaces_in_scope(
    state: &AppState,
    claims: &Claims,
    q: &NetworkPolicyQuery,
) -> Result<Vec<String>, AppError> {
    let scope = namespace_scope_from_query(
        claims,
        &state.config.default_namespace,
        q.namespace.as_deref(),
    )?;
    match scope {
        crate::namespace_scope::NamespaceScope::ClusterWide => {
            let client = create_client()
                .await
                .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
            let api: Api<k8s_openapi::api::core::v1::Namespace> = Api::all(client);
            Ok(api
                .list(&ListParams::default().limit(500))
                .await
                .map_err(crate::error::AppError::from)?
                .items
                .into_iter()
                .filter_map(|n| n.metadata.name)
                .filter(|ns| crate::namespace_scope::include_namespace(ns, &scope))
                .collect())
        }
        crate::namespace_scope::NamespaceScope::Namespaces(ns) => Ok(ns),
    }
}

fn cilium_api(client: Client, ns: &str) -> Api<DynamicObject> {
    let gvk = GroupVersionKind::gvk("cilium.io", "v2", "CiliumNetworkPolicy");
    let ar = ApiResource::from_gvk_with_plural(&gvk, "ciliumnetworkpolicies");
    Api::namespaced_with(client, ns, &ar)
}

/// List NetworkPolicies in a namespace (defaults to configured default namespace).
pub async fn list_network_policies(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<Json<Vec<NetworkPolicySummary>>, AppError> {
    let namespaces = namespaces_in_scope(&state, &claims, &q).await?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;

    let mut out = Vec::new();
    for ns in namespaces {
        let api: Api<NetworkPolicy> = Api::namespaced(client.clone(), &ns);
        let list = api
            .list(&ListParams::default().limit(500))
            .await
            .map_err(crate::error::AppError::from)?;

        for np in list.items {
        let name = np.metadata.name.clone().unwrap_or_default();
        let namespace = np
            .metadata
            .namespace
            .clone()
            .unwrap_or_else(|| ns.clone());
        let pod_sel = np
            .spec
            .as_ref()
            .map(|s| serde_json::to_value(&s.pod_selector).unwrap_or(json!({})))
            .unwrap_or(json!({}));
        let policy_types: Vec<String> = np
            .spec
            .as_ref()
            .and_then(|s| s.policy_types.clone())
            .unwrap_or_default();

        out.push(NetworkPolicySummary {
            name,
            namespace,
            pod_selector: pod_sel,
            policy_types,
        });
        }
    }

    Ok(Json(out))
}

/// Get one NetworkPolicy by name.
pub async fn get_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<Json<NetworkPolicy>, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    let np = api.get(&name).await.map_err(|e| {
        if matches!(&e, kube::Error::Api(ae) if ae.code == 404) {
            AppError::NotFound(format!("NetworkPolicy {}/{}", ns, name))
        } else {
            e.into()
        }
    })?;
    Ok(Json(np))
}

/// Create a NetworkPolicy (body must include `metadata.name` matching path is optional — we set namespace).
pub async fn create_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(mut np): Json<NetworkPolicy>,
) -> Result<(StatusCode, Json<NetworkPolicy>), AppError> {
    let ns = default_ns(&state, &claims, &q)?;
    if np
        .metadata
        .name
        .as_ref()
        .map_or(true, |n| n.is_empty())
    {
        return Err(AppError::ValidationError(
            "metadata.name is required".to_string(),
        ));
    }
    np.metadata.namespace = Some(ns.clone());

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    let created = api
        .create(&PostParams::default(), &np)
        .await
        .map_err(crate::error::AppError::from)?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Replace a NetworkPolicy (full object including resourceVersion).
pub async fn replace_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(mut np): Json<NetworkPolicy>,
) -> Result<Json<NetworkPolicy>, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    np.metadata.namespace = Some(ns.clone());
    np.metadata.name = Some(name.clone());

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    let updated = api
        .replace(&name, &PostParams::default(), &np)
        .await
        .map_err(crate::error::AppError::from)?;
    Ok(Json(updated))
}

/// JSON merge patch (RFC7386) for `.spec` and labels.
pub async fn patch_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(patch): Json<Value>,
) -> Result<Json<NetworkPolicy>, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    let patched = api
        .patch(
            &name,
            &PatchParams::apply("ragnarok").force(),
            &Patch::Merge(patch),
        )
        .await
        .map_err(crate::error::AppError::from)?;
    Ok(Json(patched))
}

pub async fn delete_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<StatusCode, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    match api.delete(&name, &DeleteParams::default()).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(kube::Error::Api(ae)) if ae.code == 404 => Err(AppError::NotFound(format!(
            "NetworkPolicy {}/{}",
            ns, name
        ))),
        Err(e) => Err(e.into()),
    }
}

#[derive(Debug, Deserialize)]
pub struct DryRunNetworkPolicyBody {
    pub policy: NetworkPolicy,
}

/// Server-side dry-run create (validates admission; no object persisted).
pub async fn dry_run_create_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(body): Json<DryRunNetworkPolicyBody>,
) -> Result<Json<Value>, AppError> {
    let ns = default_ns(&state, &claims, &q)?;
    let mut np = body.policy;
    np.metadata.namespace = Some(ns.clone());
    if np
        .metadata
        .name
        .as_ref()
        .map_or(true, |n| n.is_empty())
    {
        return Err(AppError::ValidationError(
            "policy.metadata.name is required".to_string(),
        ));
    }

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client, &ns);
    let pp = PostParams {
        dry_run: true,
        ..Default::default()
    };
    let res = api.create(&pp, &np).await.map_err(crate::error::AppError::from)?;
    Ok(Json(serde_json::to_value(&res).unwrap_or(json!({}))))
}

#[derive(Debug, Deserialize)]
pub struct SimulateNetworkPolicyBody {
    pub proposed: NetworkPolicy,
    /// When set, load this existing policy and return a shallow `spec` diff.
    pub compare_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NetworkPolicySimulateResponse {
    pub dry_run: Value,
    pub spec_diff: Option<Value>,
}

fn shallow_spec_diff(existing: &Value, proposed: &Value) -> Value {
    let e = existing.get("spec").cloned().unwrap_or(json!({}));
    let p = proposed.get("spec").cloned().unwrap_or(json!({}));
    let eo = e.as_object();
    let po = p.as_object();
    match (eo, po) {
        (Some(em), Some(pm)) => {
            let mut only_e: Vec<String> = Vec::new();
            let mut only_p: Vec<String> = Vec::new();
            let mut changed: Vec<String> = Vec::new();
            for k in em.keys() {
                if !pm.contains_key(k) {
                    only_e.push(k.clone());
                }
            }
            for k in pm.keys() {
                if !em.contains_key(k) {
                    only_p.push(k.clone());
                }
            }
            for k in em.keys() {
                if let (Some(a), Some(b)) = (em.get(k), pm.get(k)) {
                    if a != b {
                        changed.push(k.clone());
                    }
                }
            }
            json!({
                "only_in_existing_spec_keys": only_e,
                "only_in_proposed_spec_keys": only_p,
                "changed_spec_keys": changed,
            })
        }
        _ => json!({ "note": "spec diff requires object-shaped spec fields" }),
    }
}

/// Dry-run create plus optional shallow diff vs an existing policy's `.spec`.
pub async fn simulate_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(body): Json<SimulateNetworkPolicyBody>,
) -> Result<Json<NetworkPolicySimulateResponse>, AppError> {
    let ns = default_ns(&state, &claims, &q)?;
    let mut proposed = body.proposed;
    proposed.metadata.namespace = Some(ns.clone());
    if proposed
        .metadata
        .name
        .as_ref()
        .map_or(true, |n| n.is_empty())
    {
        return Err(AppError::ValidationError(
            "proposed.metadata.name is required".to_string(),
        ));
    }

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api: Api<NetworkPolicy> = Api::namespaced(client.clone(), &ns);
    let pp = PostParams {
        dry_run: true,
        ..Default::default()
    };
    let dry = api
        .create(&pp, &proposed)
        .await
        .map_err(crate::error::AppError::from)?;
    let dry_v = serde_json::to_value(&dry).unwrap_or(json!({}));

    let spec_diff = if let Some(cn) = body.compare_name {
        crate::routes::validate_k8s_name(&cn, "compare_name")?;
        let existing = api.get(&cn).await.ok();
        existing.map(|ex| {
            let ev = serde_json::to_value(&ex).unwrap_or(json!({}));
            let pv = serde_json::to_value(&proposed).unwrap_or(json!({}));
            shallow_spec_diff(&ev, &pv)
        })
    } else {
        None
    };

    Ok(Json(NetworkPolicySimulateResponse {
        dry_run: dry_v,
        spec_diff,
    }))
}

// ── CiliumNetworkPolicy (dynamic) ─────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct CiliumPolicySummary {
    pub name: String,
    pub namespace: String,
}

pub async fn list_cilium_network_policies(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<Json<Vec<CiliumPolicySummary>>, AppError> {
    let ns = default_ns(&state, &claims, &q)?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api = cilium_api(client, &ns);
    let list = api
        .list(&ListParams::default().limit(500))
        .await
        .map_err(|e| {
            tracing::debug!("CiliumNetworkPolicy list: {}", e);
            AppError::Internal(format!(
                "CiliumNetworkPolicy list failed (is Cilium installed?): {}",
                e
            ))
        })?;

    let out: Vec<CiliumPolicySummary> = list
        .items
        .into_iter()
        .filter_map(|o| {
            Some(CiliumPolicySummary {
                name: o.metadata.name?,
                namespace: o.metadata.namespace.unwrap_or_else(|| ns.clone()),
            })
        })
        .collect();
    Ok(Json(out))
}

pub async fn get_cilium_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<Json<Value>, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api = cilium_api(client, &ns);
    let obj = api.get(&name).await.map_err(crate::error::AppError::from)?;
    Ok(Json(serde_json::to_value(&obj).unwrap_or(json!({}))))
}

pub async fn create_cilium_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(value): Json<Value>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let ns = default_ns(&state, &claims, &q)?;
    let mut obj: DynamicObject = serde_json::from_value(value).map_err(|e| {
        AppError::ValidationError(format!("Invalid CiliumNetworkPolicy JSON: {}", e))
    })?;
    obj.metadata.namespace = Some(ns.clone());
    if obj
        .metadata
        .name
        .as_ref()
        .map_or(true, |n| n.is_empty())
    {
        return Err(AppError::ValidationError(
            "metadata.name is required".to_string(),
        ));
    }

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api = cilium_api(client, &ns);
    let created = api
        .create(&PostParams::default(), &obj)
        .await
        .map_err(crate::error::AppError::from)?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::to_value(&created).unwrap_or(json!({}))),
    ))
}

pub async fn replace_cilium_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
    Json(value): Json<Value>,
) -> Result<Json<Value>, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    let mut obj: DynamicObject = serde_json::from_value(value).map_err(|e| {
        AppError::ValidationError(format!("Invalid CiliumNetworkPolicy JSON: {}", e))
    })?;
    obj.metadata.namespace = Some(ns.clone());
    obj.metadata.name = Some(name.clone());

    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api = cilium_api(client, &ns);
    let updated = api
        .replace(&name, &PostParams::default(), &obj)
        .await
        .map_err(crate::error::AppError::from)?;
    Ok(Json(serde_json::to_value(&updated).unwrap_or(json!({}))))
}

pub async fn delete_cilium_network_policy(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
    Query(q): Query<NetworkPolicyQuery>,
) -> Result<StatusCode, AppError> {
    crate::routes::validate_k8s_name(&name, "Policy name")?;
    let ns = default_ns(&state, &claims, &q)?;
    let client = create_client()
        .await
        .map_err(|e| AppError::Internal(format!("Kubernetes client: {}", e)))?;
    let api = cilium_api(client, &ns);
    match api.delete(&name, &DeleteParams::default()).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(kube::Error::Api(ae)) if ae.code == 404 => Err(AppError::NotFound(format!(
            "CiliumNetworkPolicy {}/{}",
            ns, name
        ))),
        Err(e) => Err(e.into()),
    }
}
