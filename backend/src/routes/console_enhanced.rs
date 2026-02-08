use axum::{
    extract::{Path, ws::{WebSocket, WebSocketUpgrade, Message}, State},
    response::Response,
};
use futures::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{info, error, debug};

use crate::services::VmService;

/// WebSocket console handler
pub async fn console_handler(
    Path(id): Path<String>,
    ws: WebSocketUpgrade,
    State(vm_service): State<Arc<VmService>>,
) -> Response {
    info!("WebSocket console connection requested for VM: {}", id);

    ws.on_upgrade(move |socket| handle_console_socket(socket, id, vm_service))
}

async fn handle_console_socket(socket: WebSocket, vm_id: String, vm_service: Arc<VmService>) {
    info!("WebSocket console connected for VM: {}", vm_id);

    let (mut ws_sender, mut ws_receiver) = socket.split();

    // Parse VM ID
    let (namespace, name) = parse_vm_id(&vm_id);

    // TODO: Connect to KubeVirt VNC or serial console
    // For now, send a welcome message and echo back user input

    if let Err(e) = ws_sender.send(Message::Text(format!(
        "KubeVM Studio Console\r\nConnecting to VM: {}/{}\r\n\r\n",
        namespace, name
    ))).await {
        error!("Failed to send welcome message: {}", e);
        return;
    }

    // Echo loop for demonstration
    while let Some(msg) = ws_receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                debug!("Received text: {}", text);

                // Echo back
                if let Err(e) = ws_sender.send(Message::Text(text)).await {
                    error!("Failed to send message: {}", e);
                    break;
                }
            }
            Ok(Message::Binary(data)) => {
                debug!("Received binary data: {} bytes", data.len());

                // Echo back binary data (for VNC)
                if let Err(e) = ws_sender.send(Message::Binary(data)).await {
                    error!("Failed to send binary data: {}", e);
                    break;
                }
            }
            Ok(Message::Close(frame)) => {
                info!("WebSocket closing: {:?}", frame);
                break;
            }
            Ok(Message::Ping(data)) => {
                if let Err(e) = ws_sender.send(Message::Pong(data)).await {
                    error!("Failed to send pong: {}", e);
                    break;
                }
            }
            Ok(Message::Pong(_)) => {}
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        }
    }

    info!("WebSocket console disconnected for VM: {}", vm_id);
}

/// Connect to KubeVirt VNC console
async fn connect_to_vnc_console(namespace: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement actual VNC connection to KubeVirt
    // This would use virtctl vnc or direct connection to virt-vnc service

    info!("Connecting to VNC console for VM: {}/{}", namespace, name);

    // Example pseudocode:
    // 1. Create a subresource connection to the VMI
    // 2. Establish VNC connection
    // 3. Proxy VNC protocol over WebSocket

    Ok(())
}

/// Connect to KubeVirt serial console
async fn connect_to_serial_console(namespace: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement actual serial console connection

    info!("Connecting to serial console for VM: {}/{}", namespace, name);

    // Example pseudocode:
    // 1. Use KubeVirt API to get serial console connection
    // 2. Stream I/O over WebSocket

    Ok(())
}

fn parse_vm_id(id: &str) -> (String, String) {
    if let Some((ns, name)) = id.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        ("default".to_string(), id.to_string())
    }
}
