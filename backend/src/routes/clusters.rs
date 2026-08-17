// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::AppError;
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use k8s_openapi::api::core::v1::Node;
use kube::api::ListParams;
use kube::Api;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterInfo {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub api_server_url: String,
    pub is_default: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterClusterRequest {
    pub name: String,
    pub description: Option<String>,
    pub api_server_url: String,
    pub kubeconfig_path: Option<String>,
    pub is_default: Option<bool>,
}

/// Get a single registered cluster by id
pub async fn get_cluster(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ClusterInfo>, AppError> {
    let row = sqlx::query_as::<_, ClusterRow>(
        "SELECT id, name, description, api_server_url, is_default, created_at FROM clusters WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to load cluster: {}", e)))?;

    match row {
        Some(r) => Ok(Json(ClusterInfo {
            id: r.id,
            name: r.name,
            description: r.description,
            api_server_url: r.api_server_url,
            is_default: r.is_default != 0,
            created_at: r.created_at,
        })),
        None => Err(AppError::NotFound(format!("Cluster '{}' not found", id))),
    }
}

/// List all registered clusters
pub async fn list_clusters(
    State(state): State<AppState>,
) -> Result<Json<Vec<ClusterInfo>>, AppError> {
    let rows = sqlx::query_as::<_, ClusterRow>(
        "SELECT id, name, description, api_server_url, is_default, created_at FROM clusters ORDER BY name"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to list clusters: {}", e)))?;

    Ok(Json(
        rows.into_iter()
            .map(|r| ClusterInfo {
                id: r.id,
                name: r.name,
                description: r.description,
                api_server_url: r.api_server_url,
                is_default: r.is_default != 0,
                created_at: r.created_at,
            })
            .collect(),
    ))
}

/// Register a new cluster (admin only)
pub async fn register_cluster(
    State(state): State<AppState>,
    Json(payload): Json<RegisterClusterRequest>,
) -> Result<(StatusCode, Json<ClusterInfo>), AppError> {
    crate::routes::validate_k8s_name(&payload.name, "Cluster name")?;

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let is_default = payload.is_default.unwrap_or(false);

    sqlx::query(
        "INSERT INTO clusters (id, name, description, api_server_url, kubeconfig_path, is_default, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&id)
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.api_server_url)
    .bind(&payload.kubeconfig_path)
    .bind(is_default as i32)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| {
        let msg = e.to_string();
        if msg.contains("UNIQUE") {
            AppError::Conflict(format!("Cluster '{}' already registered", payload.name))
        } else {
            AppError::Internal(format!("Failed to register cluster: {}", e))
        }
    })?;

    state.cluster_manager.invalidate(Some(&id)).await;

    Ok((
        StatusCode::CREATED,
        Json(ClusterInfo {
            id,
            name: payload.name,
            description: payload.description,
            api_server_url: payload.api_server_url,
            is_default,
            created_at: now,
        }),
    ))
}

#[derive(Debug, Serialize)]
pub struct ClusterHealth {
    pub cluster_id: String,
    pub reachable: bool,
    pub node_count: u32,
    pub kubevirt_detected: bool,
    pub message: Option<String>,
}

/// Probe API connectivity and basic cluster facts for the UI cluster selector.
pub async fn cluster_health(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ClusterHealth>, AppError> {
    let row = sqlx::query_as::<_, ClusterRow>(
        "SELECT id, name, description, api_server_url, is_default, created_at FROM clusters WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to load cluster: {}", e)))?;

    let Some(row) = row else {
        return Err(AppError::NotFound(format!("Cluster '{}' not found", id)));
    };

    let cluster_key = Some(row.id.as_str());
    match state.cluster_manager.get_client(cluster_key).await {
        Ok(client) => {
            let nodes_api = Api::<Node>::all(client.clone());
            let node_count = nodes_api
                .list(&ListParams::default().limit(500))
                .await
                .map(|l| l.items.len() as u32)
                .unwrap_or(0);

            let kubevirt_detected = Api::<k8s_openapi::api::core::v1::Pod>::all(client)
                .list(
                    &ListParams::default()
                        .labels("kubevirt.io=virt-handler")
                        .limit(1),
                )
                .await
                .map(|l| !l.items.is_empty())
                .unwrap_or(false);

            Ok(Json(ClusterHealth {
                cluster_id: row.id,
                reachable: true,
                node_count,
                kubevirt_detected,
                message: None,
            }))
        }
        Err(e) => Ok(Json(ClusterHealth {
            cluster_id: row.id,
            reachable: false,
            node_count: 0,
            kubevirt_detected: false,
            message: Some(e.to_string()),
        })),
    }
}

/// Delete a cluster (admin only)
pub async fn delete_cluster(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM clusters WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete cluster: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Cluster '{}' not found", id)));
    }
    state.cluster_manager.invalidate(Some(&id)).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(sqlx::FromRow)]
struct ClusterRow {
    id: String,
    name: String,
    description: Option<String>,
    api_server_url: String,
    is_default: i32,
    created_at: String,
}
