use axum::{
    extract::Path,
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::models::{Network, AttachNetworkRequest};

pub async fn list_networks() -> Result<Json<Vec<Network>>, (StatusCode, Json<Value>)> {
    tracing::info!("Listing networks");

    // TODO: Implement actual network listing from Kubernetes

    Ok(Json(vec![]))
}

pub async fn attach_network(
    Path(id): Path<String>,
    Json(payload): Json<AttachNetworkRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    tracing::info!("Attaching network {} to VM {}", payload.network_name, id);

    // TODO: Implement network attachment to VM

    Ok(Json(json!({
        "status": "attached",
        "vm_id": id,
        "network": payload.network_name,
    })))
}
