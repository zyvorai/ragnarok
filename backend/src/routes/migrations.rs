use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};

use crate::error::AppError;
use crate::routes::{parse_vm_id, PaginatedResponse, PaginationParams};
use crate::services::migration_service::{MigrationDetail, MigrationSummary};
use crate::AppState;

#[derive(Debug, serde::Deserialize, Default)]
pub struct MigrateRequest {
    pub target_node: Option<String>,
}

/// Trigger a live migration for a VM, optionally targeting a specific node.
pub async fn migrate_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
    payload: Option<Json<MigrateRequest>>,
) -> Result<(StatusCode, Json<MigrationDetail>), AppError> {
    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;

    // If a target node is specified, validate it
    if let Some(ref p) = payload {
        if let Some(ref target) = p.target_node {
            crate::routes::validate_k8s_name(target, "Target node")?;
        }
    }

    let target_node = payload
        .as_ref()
        .and_then(|p| p.target_node.as_deref());

    let detail = state
        .migration_service
        .migrate_vm_to(&namespace, &name, target_node)
        .await?;
    Ok((StatusCode::CREATED, Json(detail)))
}

/// List all migrations in the default namespace with pagination.
pub async fn list_migrations(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<MigrationSummary>>, AppError> {
    let migrations = state
        .migration_service
        .list_migrations(&state.config.default_namespace)
        .await?;
    Ok(Json(PaginatedResponse::from_vec(migrations, &pagination)))
}

/// Get a specific migration's status.
pub async fn get_migration(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<MigrationDetail>, AppError> {
    crate::routes::validate_k8s_name(&name, "Migration name")?;
    let detail = state
        .migration_service
        .get_migration_status(&state.config.default_namespace, &name)
        .await?;
    Ok(Json(detail))
}

/// Cancel (delete) a migration.
pub async fn cancel_migration(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    crate::routes::validate_k8s_name(&name, "Migration name")?;
    state
        .migration_service
        .cancel_migration(&state.config.default_namespace, &name)
        .await?;
    Ok(Json(serde_json::json!({
        "status": "cancelled",
        "migration": name
    })))
}
