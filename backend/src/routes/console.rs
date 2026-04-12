use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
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
    info!("WebSocket console connection requested for VM: {id}");

    let (namespace, name) = match crate::routes::parse_vm_id(&id, &state.config.default_namespace) {
        Ok(parsed) => parsed,
        Err(_) => {
            warn!("Invalid VM identifier for console: {}", id);
            return ws.on_upgrade(|socket| async {
                send_error_and_close(socket, "Invalid VM identifier").await;
            });
        }
    };

    let console_type = match query.console_type.as_deref() {
        Some("vnc") => ConsoleType::Vnc,
        _ => ConsoleType::Serial, // Default to serial (text-based, works with xterm.js)
    };

    ws.on_upgrade(move |socket| handle_console_socket(state, socket, namespace, name, console_type))
}

/// Proxy WebSocket data between the browser client and KubeVirt subresource API
async fn handle_console_socket(
    state: AppState,
    client_socket: WebSocket,
    namespace: String,
    vm_name: String,
    console_type: ConsoleType,
) {
    info!("WebSocket console connected for VM {namespace}/{vm_name} (type: {console_type:?})");

    // Check if VM is running
    match state
        .console_service
        .is_console_available(&namespace, &vm_name)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            send_error_and_close(client_socket, "VM is not running. Start the VM first.").await;
            return;
        }
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to check VM status: {e}")).await;
            return;
        }
    }

    // Build the KubeVirt subresource WebSocket URL
    let url = match crate::services::console_service::ConsoleService::get_subresource_url(
        &namespace,
        &vm_name,
        &console_type,
    ) {
        Ok(u) => u,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Invalid parameters: {e}")).await;
            return;
        }
    };

    info!("Connecting to KubeVirt console: {url}");

    // Connect to KubeVirt via the kube client's WebSocket support
    let request = match http::Request::get(&url).body(vec![]) {
        Ok(r) => r,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to build request: {e}")).await;
            return;
        }
    };

    let kube_client = state.console_service.client().clone();
    let kubevirt_ws = match kube_client.connect(request).await {
        Ok(ws) => ws,
        Err(e) => {
            error!("Failed to connect to KubeVirt console for {namespace}/{vm_name}: {e}");
            send_error_and_close(
                client_socket,
                &format!("Failed to connect to VM console: {e}"),
            )
            .await;
            return;
        }
    };

    info!("KubeVirt console proxy established for {namespace}/{vm_name}");

    // Split both WebSocket connections into read/write halves
    let (mut client_write, mut client_read) = client_socket.split();
    let (mut kubevirt_write, mut kubevirt_read) = kubevirt_ws.split();

    // Send connected status to client
    let status_msg = serde_json::json!({
        "status": "connected",
        "vm": format!("{namespace}/{vm_name}"),
        "console_type": format!("{console_type:?}"),
    });
    if let Ok(json) = serde_json::to_string(&status_msg) {
        let _ = client_write.send(Message::Text(json.into())).await;
    }

    // Proxy: client -> KubeVirt (with idle timeout)
    let idle_timeout = std::time::Duration::from_secs(300); // 5 minute idle timeout
    let client_to_kube = async {
        while let Some(msg) = tokio::time::timeout(idle_timeout, client_read.next()).await
            .unwrap_or_else(|_| {
                warn!("Client WebSocket idle timeout for {namespace}/{vm_name}");
                None
            }) {
            match msg {
                Ok(Message::Text(text)) => {
                    // KubeVirt serial console expects binary frames with channel prefix
                    // Channel 0 = stdin
                    let mut data = vec![0u8]; // channel 0
                    data.extend_from_slice(text.as_bytes());
                    if kubevirt_write
                        .send(tokio_tungstenite::tungstenite::Message::Binary(
                            Bytes::from(data),
                        ))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(Message::Binary(data)) => {
                    let mut prefixed = vec![0u8];
                    prefixed.extend_from_slice(&data);
                    if kubevirt_write
                        .send(tokio_tungstenite::tungstenite::Message::Binary(
                            Bytes::from(prefixed),
                        ))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(Message::Close(_)) => {
                    break;
                }
                Err(_) => {
                    break;
                }
                _ => {}
            }
        }
    };

    // Proxy: KubeVirt -> client (with idle timeout)
    let kube_to_client = async {
        while let Some(msg) = tokio::time::timeout(idle_timeout, kubevirt_read.next()).await
            .unwrap_or_else(|_| {
                warn!("KubeVirt WebSocket idle timeout for {namespace}/{vm_name}");
                None
            }) {
            match msg {
                Ok(tokio_tungstenite::tungstenite::Message::Binary(data)) => {
                    // KubeVirt prefixes data with channel byte (0=stdout, 1=stderr)
                    if data.len() > 1 {
                        let payload = &data[1..]; // strip channel prefix
                        if client_write
                            .send(Message::Binary(Bytes::copy_from_slice(payload)))
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                }
                Ok(tokio_tungstenite::tungstenite::Message::Text(text)) => {
                    if client_write
                        .send(Message::Text(text.to_string().into()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(tokio_tungstenite::tungstenite::Message::Close(_)) => {
                    break;
                }
                Err(e) => {
                    warn!("KubeVirt console stream error: {e}");
                    break;
                }
                _ => {}
            }
        }
    };

    // Run both directions concurrently, stop when either ends
    tokio::select! {
        _ = client_to_kube => {
            info!("Client disconnected from console {namespace}/{vm_name}");
        }
        _ = kube_to_client => {
            info!("KubeVirt console closed for {namespace}/{vm_name}");
        }
    }

    info!("Console proxy ended for {namespace}/{vm_name}");
}

async fn send_error_and_close(mut socket: WebSocket, message: &str) {
    warn!("Sending error to console client: {}", message);
    let error_msg = serde_json::json!({
        "status": "error",
        "message": message,
    });
    if let Ok(json) = serde_json::to_string(&error_msg) {
        let _ = socket.send(Message::Text(json.into())).await;
    }
    let _ = socket.close().await;
}
