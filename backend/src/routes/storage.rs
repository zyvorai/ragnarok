use axum::{
    extract::Path,
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};

use crate::models::{Volume, AttachVolumeRequest};

pub async fn list_volumes() -> Result<Json<Vec<Volume>>, (StatusCode, Json<Value>)> {
    tracing::info!("Listing storage volumes");

    // TODO: Implement actual volume listing from Kubernetes CSI

    Ok(Json(vec![]))
}

pub async fn attach_volume(
    Path(id): Path<String>,
    Json(payload): Json<AttachVolumeRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    tracing::info!("Attaching volume {} to VM {}", payload.volume_name, id);

    // TODO: Implement volume attachment to VM

    Ok(Json(json!({
        "status": "attached",
        "vm_id": id,
        "volume": payload.volume_name,
    })))
}
