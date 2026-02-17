use axum::{
    extract::{Path, Query, State, ws::{WebSocket, WebSocketUpgrade, Message}},
    response::Response,
};
use serde::Deserialize;
use tracing::{info, warn, error};

use crate::AppState;
use crate::services::console_service::ConsoleType;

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

    // Parse VM ID (namespace/name or just name)
    let (namespace, name) = if let Some((ns, vm_name)) = id.split_once('/') {
        (ns.to_string(), vm_name.to_string())
    } else {
        ("default".to_string(), id.clone())
    };

    // Determine console type (vnc or serial)
    let console_type = match query.console_type.as_deref() {
        Some("serial") => ConsoleType::Serial,
        _ => ConsoleType::Vnc, // Default to VNC
    };

    info!(
        "Console type: {:?} for VM {}/{}",
        console_type, namespace, name
    );

    ws.on_upgrade(move |socket| handle_console_socket(state, socket, namespace, name, console_type))
}

/// Handle the WebSocket connection
async fn handle_console_socket(
    state: AppState,
    mut socket: WebSocket,
    namespace: String,
    vm_name: String,
    console_type: ConsoleType,
) {
    info!(
        "WebSocket console connected for VM {}/{} (type: {:?})",
        namespace, vm_name, console_type
    );

    // Get console information
    match state
        .console_service
        .get_console_info(&namespace, &vm_name, console_type)
        .await
    {
        Ok(console_info) => {
            info!("Console available for VM {}/{}", namespace, vm_name);

            // Send connection info to client
            let info_msg = serde_json::json!({
                "status": "ready",
                "message": "Console connection available",
                "vm": format!("{}/{}", namespace, vm_name),
                "console_type": format!("{:?}", console_info.console_type),
                "subresource": console_info.subresource_path,
                "note": "Full WebSocket proxy implementation requires KubeVirt subresource API access with authentication. Use virtctl or direct KubeVirt API access for production console access."
            });

            if let Ok(json_str) = serde_json::to_string(&info_msg) {
                let _ = socket.send(Message::Text(json_str)).await;
            }

            // In a full implementation, this is where you would:
            // 1. Establish WebSocket connection to KubeVirt subresource:
            //    wss://<k8s-api>/apis/subresources.kubevirt.io/v1/namespaces/{ns}/virtualmachineinstances/{name}/{vnc|console}
            // 2. Forward authentication headers (bearer token from kubeconfig)
            // 3. Proxy binary data bidirectionally between client and KubeVirt
            // 4. Handle connection lifecycle (ping/pong, close frames, errors)
            //
            // For production use:
            // - Use virtctl (CLI tool) for direct console access
            // - Implement OAuth2/OIDC proxy with proper authentication
            // - Use noVNC or xterm.js on frontend for VNC/serial rendering
            //
            // Example with virtctl:
            //   virtctl vnc <vm-name>
            //   virtctl console <vm-name>

            warn!(
                "Console WebSocket proxy not fully implemented. VM {}/{} console available via virtctl",
                namespace, vm_name
            );

            // Keep connection alive for a moment to show the message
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
                let _ = socket.send(Message::Text(json_str)).await;
            }
        }
    }

    // Close the connection
    let _ = socket.close().await;
    info!("Console WebSocket closed for VM {}/{}", namespace, vm_name);
}
