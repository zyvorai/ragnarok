use axum::{
    extract::{Path, State},
    response::Json,
};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::models::{AttachNetworkRequest, Network};
use crate::routes::parse_vm_id;
use crate::AppState;

/// List all available networks
pub async fn list_networks(State(state): State<AppState>) -> Result<Json<Vec<Network>>, AppError> {
    tracing::info!("Listing networks");

    let networks = state
        .network_service
        .list_networks(Some(&state.config.default_namespace))
        .await?;

    Ok(Json(networks))
}

/// Attach a network to a VM
pub async fn attach_network(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AttachNetworkRequest>,
) -> Result<Json<Value>, AppError> {
    tracing::info!("Attaching network {} to VM {}", payload.network_name, id);

    let (namespace, name) = parse_vm_id(&id, &state.config.default_namespace)?;

    state
        .network_service
        .attach_network(
            &namespace,
            &name,
            &payload.network_name,
            payload.interface_name.as_deref(),
        )
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Network attachment initiated (requires VM spec update)",
        "vm_id": id,
        "namespace": namespace,
        "vm_name": name,
        "network": payload.network_name,
    })))
}
