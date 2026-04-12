use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};

use crate::error::AppError;
use crate::routes::parse_vm_id;
use crate::services::migration_service::{MigrationDetail, MigrationSummary};
use crate::AppState;

/// Trigger a live migration for a VM.
pub async fn migrate_vm(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<MigrationDetail>), AppError> {
    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;
    let detail = state
        .migration_service
        .migrate_vm(&namespace, &name)
        .await?;
    Ok((StatusCode::CREATED, Json(detail)))
}

/// List all migrations in the default namespace.
pub async fn list_migrations(
    State(state): State<AppState>,
) -> Result<Json<Vec<MigrationSummary>>, AppError> {
    let migrations = state
        .migration_service
        .list_migrations(&state.config.default_namespace)
        .await?;
    Ok(Json(migrations))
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
