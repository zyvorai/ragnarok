// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::{AppError, Result};
use crate::kata::{catalog, digest, inventory, pools, workload};
use crate::middleware::permissions::{check_permission, Permission};
use crate::routes::{allowed_namespaces, enforce_namespace_access};
use crate::services::auth_service::Claims;
use crate::AppState;

pub async fn get_inventory(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<inventory::Inventory>> {
    check_permission(&claims, Permission::KataRead)?;
    Ok(Json(
        inventory::inventory(state.kube.client().await?).await?,
    ))
}

pub async fn get_templates(
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<catalog::Template>>> {
    check_permission(&claims, Permission::KataRead)?;
    Ok(Json(catalog::templates()))
}

pub async fn list_pools(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<pools::PoolEntry>>> {
    check_permission(&claims, Permission::KataRead)?;
    Ok(Json(pools::list_pools(&state.kube.client().await?).await?))
}

pub async fn create_pool(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(pool): Json<pools::RuntimePool>,
) -> Result<(StatusCode, Json<pools::RuntimePool>)> {
    check_permission(&claims, Permission::PoolManage)?;
    pools::create_pool(&state.kube.client().await?, &pool).await?;
    Ok((StatusCode::CREATED, Json(pool)))
}

pub async fn delete_pool(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(name): Path<String>,
) -> Result<StatusCode> {
    check_permission(&claims, Permission::PoolManage)?;
    pools::delete_pool(&state.kube.client().await?, &name).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_workloads(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<workload::Workload>>> {
    check_permission(&claims, Permission::KataRead)?;
    let scope = allowed_namespaces(&claims, &state.config.default_namespace);
    let client = state.kube.client().await?;
    Ok(Json(workload::list(client, scope.as_deref()).await?))
}

pub async fn create_workload(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<workload::WorkloadRequest>,
) -> Result<(StatusCode, Json<workload::Workload>)> {
    check_permission(&claims, Permission::KataWrite)?;
    enforce_namespace_access(
        &req.namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    let has_annotations = req.annotations.as_ref().is_some_and(|a| !a.is_empty());
    if has_annotations && !claims.role.eq_ignore_ascii_case("admin") {
        return Err(AppError::Forbidden(
            "Only admins may set pod annotations".to_string(),
        ));
    }
    let created = workload::create(state.kube.client().await?, &req).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn delete_workload(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path((namespace, name)): Path<(String, String)>,
) -> Result<StatusCode> {
    check_permission(&claims, Permission::KataWrite)?;
    enforce_namespace_access(
        &namespace,
        &state.config.default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    workload::delete(state.kube.client().await?, &namespace, &name).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DigestRequest {
    pub launch_digest: String,
}

pub async fn check_digest(
    Extension(claims): Extension<Claims>,
    Json(req): Json<DigestRequest>,
) -> Result<Json<Value>> {
    check_permission(&claims, Permission::KataRead)?;
    let allow = std::env::var(digest::ALLOW_LIST_ENV).unwrap_or_default();
    Ok(Json(json!({
        "result": digest::check(&req.launch_digest, &allow),
        "note": "String comparison with the configured allow list. No attestation quote is verified.",
    })))
}
