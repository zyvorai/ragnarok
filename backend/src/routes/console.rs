use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::Response,
};
use futures_util::SinkExt;
use serde::Deserialize;
use tracing::{error, info, warn};

use crate::services::console_service::ConsoleType;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ConsoleQuery {
    #[serde(rename = "type")]
    pub console_type: Option<String>,
}

/// WebSocket handler for VM console access
pub async fn console_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ConsoleQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    info!("WebSocket console connection requested for VM: {}", id);

    let (namespace, name) = if let Some((ns, vm_name)) = id.split_once('/') {
        (ns.to_string(), vm_name.to_string())
    } else {
        ("default".to_string(), id.clone())
    };

    let console_type = match query.console_type.as_deref() {
        Some("serial") => ConsoleType::Serial,
        _ => ConsoleType::Vnc,
    };

    info!(
        "Console type: {:?} for VM {}/{}",
        console_type, namespace, name
    );

    ws.on_upgrade(move |socket| handle_console_socket(state, socket, namespace, name, console_type))
}

async fn handle_console_socket(
    _state: AppState,
    mut socket: WebSocket,
    namespace: String,
    vm_name: String,
    console_type: ConsoleType,
) {
    info!(
        "WebSocket console connected for VM {}/{} (type: {:?})",
        namespace, vm_name, console_type
    );

    match _state
        .console_service
        .get_console_info(&namespace, &vm_name, console_type)
        .await
    {
        Ok(console_info) => {
            info!("Console available for VM {}/{}", namespace, vm_name);

            let info_msg = serde_json::json!({
                "status": "ready",
                "message": "Console connection available",
                "vm": format!("{}/{}", namespace, vm_name),
                "console_type": format!("{:?}", console_info.console_type),
                "subresource": console_info.subresource_path,
                "note": "Use virtctl or direct KubeVirt API access for production console access."
            });

            if let Ok(json_str) = serde_json::to_string(&info_msg) {
                let _ = socket.send(Message::Text(json_str.into())).await;
            }

            warn!(
                "Console WebSocket proxy not fully implemented. VM {}/{} console available via virtctl",
                namespace, vm_name
            );

            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
        Err(e) => {
            error!(
                "Console not available for VM {}/{}: {}",
                namespace, vm_name, e
            );

            let error_msg = serde_json::json!({
                "status": "error",
                "message": format!("Console not available: {}", e),
                "vm": format!("{}/{}", namespace, vm_name),
            });

            if let Ok(json_str) = serde_json::to_string(&error_msg) {
                let _ = socket.send(Message::Text(json_str.into())).await;
            }
        }
    }

    let _ = socket.close().await;
    info!("Console WebSocket closed for VM {}/{}", namespace, vm_name);
}
