// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{extract::State, Extension, Json};
use k8s_openapi::api::core::v1::Namespace;
use kube::api::ListParams;
use kube::Api;
use serde::Serialize;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::routes::allowed_namespaces;
use crate::services::auth_service::Claims;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct NamespaceInfo {
    pub name: String,
    pub status: String,
}

/// List Kubernetes namespaces visible to the caller (all cluster NS for admin; grants otherwise).
pub async fn list_namespaces(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Value>, AppError> {
    let default_ns = state.config.default_namespace.clone();
    let allowed = allowed_namespaces(&claims, &default_ns);
    let is_admin = allowed.is_none();

    let client = state.kube.client().await?;
    let api: Api<Namespace> = Api::all(client);
    let list = api.list(&ListParams::default()).await?;

    let mut items: Vec<NamespaceInfo> = list
        .items
        .into_iter()
        .filter_map(|ns| {
            let name = ns.metadata.name?;
            if allowed.as_ref().is_some_and(|a| !a.contains(&name)) {
                return None;
            }
            let status = ns
                .status
                .and_then(|s| s.phase)
                .unwrap_or_else(|| "Unknown".to_string());
            Some(NamespaceInfo { name, status })
        })
        .collect();

    items.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Json(json!({
        "items": items,
        "scoped": !is_admin && !claims.allowed_namespaces.is_empty(),
        "default_namespace": default_ns,
    })))
}
