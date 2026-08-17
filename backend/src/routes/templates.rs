// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Extension,
};

use crate::error::AppError;
use crate::middleware::cluster::ClusterContext;
use crate::routes::{cluster_opt, parse_vm_id_for_claims};
use crate::services::auth_service::Claims;
use crate::services::template_service::{CreateTemplateRequest, VmTemplate};
use crate::AppState;

#[derive(Debug, serde::Deserialize)]
pub struct CreateTemplateFromVmRequest {
    pub name: String,
    pub description: Option<String>,
}

/// List all VM templates
pub async fn list_templates(
    State(state): State<AppState>,
) -> Result<Json<Vec<VmTemplate>>, AppError> {
    let templates = state.template_service.list().await?;
    Ok(Json(templates))
}

/// Get a single template by ID
pub async fn get_template(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<VmTemplate>, AppError> {
    let template = state.template_service.get(&id).await?;
    Ok(Json(template))
}

/// Create a new template
pub async fn create_template(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateTemplateRequest>,
) -> Result<(StatusCode, Json<VmTemplate>), AppError> {
    let template = state
        .template_service
        .create(payload, &claims.username)
        .await?;
    Ok((StatusCode::CREATED, Json(template)))
}

/// Create a template from an existing VM's current spec.
pub async fn create_template_from_vm(
    State(state): State<AppState>,
    Extension(cluster): Extension<ClusterContext>,
    Extension(claims): Extension<Claims>,
    Path(vm_id): Path<String>,
    Json(payload): Json<CreateTemplateFromVmRequest>,
) -> Result<(StatusCode, Json<VmTemplate>), AppError> {
    let (namespace, name) =
        parse_vm_id_for_claims(&vm_id, &state.config.default_namespace, &claims)?;
    let vm = state
        .vm_service
        .get_vm(cluster_opt(&cluster), &namespace, &name)
        .await?;

    let req = CreateTemplateRequest {
        name: payload.name,
        description: payload.description,
        cpu: vm.cpu,
        memory: vm.memory,
        disk: vm.disk,
        image: vm.image,
        source_type: Some("container_disk".to_string()),
        network: None,
        auto_start: Some(true),
        ssh_keys: None,
        labels: None,
    };

    let template = state.template_service.create(req, &claims.username).await?;
    Ok((StatusCode::CREATED, Json(template)))
}

/// Delete a template
pub async fn delete_template(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    state.template_service.delete(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}
