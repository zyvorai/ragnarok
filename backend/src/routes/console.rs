// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::Response,
    Extension,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tracing::{error, info, warn};

use crate::middleware::cluster::ClusterContext;
use crate::routes::parse_vm_id_for_claims;
use crate::services::auth_service::Claims;
use crate::services::console_service::ConsoleType;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ConsoleQuery {
    #[serde(rename = "type")]
    pub console_type: Option<String>,
}

pub async fn console_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Extension(cluster): Extension<ClusterContext>,
    Path(id): Path<String>,
    Query(query): Query<ConsoleQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    info!("Console requested for VM: {id}");

    // noVNC's RFB client opens the socket with `Sec-WebSocket-Protocol: binary`
    // (see frontend VNCModal.tsx's `wsProtocols: ["binary"]`); without echoing a
    // matching subprotocol back, the browser aborts the handshake. This is a
    // no-op for the serial console path, which sends no subprotocol at all.
    let ws = ws.protocols(["binary"]);

    let (namespace, name) =
        match parse_vm_id_for_claims(&id, &state.config.default_namespace, &claims) {
            Ok(parsed) => parsed,
            Err(_) => {
                return ws.on_upgrade(|socket| async {
                    send_error_and_close(socket, "Invalid VM identifier").await;
                });
            }
        };

    let console_type = match query.console_type.as_deref() {
        Some("vnc") => ConsoleType::Vnc,
        _ => ConsoleType::Serial,
    };

    let cluster_id = cluster.0.clone();
    ws.on_upgrade(move |socket| {
        handle_console(socket, namespace, name, console_type, state, cluster_id)
    })
}

async fn handle_console(
    client_socket: WebSocket,
    namespace: String,
    vm_name: String,
    console_type: ConsoleType,
    state: AppState,
    cluster_id: Option<String>,
) {
    info!("Console connected: {namespace}/{vm_name} ({console_type:?})");

    if Command::new("which")
        .arg("virtctl")
        .output()
        .await
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        send_error_and_close(client_socket, "virtctl not found on server").await;
        return;
    }

    let kube_args = match state
        .console_service
        .virtctl_kubeconfig_args(cluster_id.as_deref())
        .await
    {
        Ok(args) => args,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Cluster config error: {e}")).await;
            return;
        }
    };

    match console_type {
        ConsoleType::Serial => handle_serial(client_socket, &namespace, &vm_name, &kube_args).await,
        ConsoleType::Vnc => handle_vnc(client_socket, &namespace, &vm_name, &kube_args).await,
    }
}

/// Serial console: pipe WebSocket ↔ virtctl console stdin/stdout
async fn handle_serial(
    client_socket: WebSocket,
    namespace: &str,
    vm_name: &str,
    kube_args: &[String],
) {
    let mut child = match Command::new("virtctl")
        .args(kube_args)
        .args(["console", vm_name, "-n", namespace])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to start console: {e}")).await;
            return;
        }
    };

    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let (mut ws_write, mut ws_read) = client_socket.split();

    let _ = ws_write.send(Message::Text(
        serde_json::json!({"status":"connected","vm":format!("{namespace}/{vm_name}"),"console_type":"Serial"}).to_string().into()
    )).await;

    let to_virtctl = async {
        while let Some(Ok(msg)) = ws_read.next().await {
            match msg {
                Message::Text(t) => {
                    let _ = stdin.write_all(t.as_bytes()).await;
                    let _ = stdin.flush().await;
                }
                Message::Binary(d) => {
                    let _ = stdin.write_all(&d).await;
                    let _ = stdin.flush().await;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };

    let from_virtctl = async {
        let mut buf = [0u8; 4096];
        loop {
            match stdout.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if ws_write
                        .send(Message::Binary(Bytes::copy_from_slice(&buf[..n])))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    };

    tokio::select! { _ = to_virtctl => {}, _ = from_virtctl => {} }
    let _ = child.kill().await;
    info!("Serial console ended for {namespace}/{vm_name}");
}

/// VNC console: virtctl vnc --proxy-only opens a local TCP port.
/// We read the port from stdout, connect TCP, then proxy TCP ↔ WebSocket.
async fn handle_vnc(
    client_socket: WebSocket,
    namespace: &str,
    vm_name: &str,
    kube_args: &[String],
) {
    let mut child = match Command::new("virtctl")
        .args(kube_args)
        .args(["vnc", "--proxy-only", vm_name, "-n", namespace])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to start VNC proxy: {e}")).await;
            return;
        }
    };

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    // Read lines until we find the port JSON: {"port":NNNNN}
    let mut line = String::new();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);

    let port: u16 = loop {
        line.clear();
        let read_result = tokio::time::timeout_at(deadline, reader.read_line(&mut line)).await;
        match read_result {
            Ok(Ok(0)) | Err(_) => {
                send_error_and_close(client_socket, "VNC proxy failed to start (timeout)").await;
                let _ = child.kill().await;
                return;
            }
            Ok(Ok(_)) => {
                let trimmed = line.trim();
                // Parse {"port":NNNNN}
                if let Some(p) = trimmed
                    .strip_prefix("{\"port\":")
                    .and_then(|s| s.strip_suffix('}'))
                {
                    if let Ok(p) = p.trim().parse::<u16>() {
                        break p;
                    }
                }
                // Also try serde
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
                    if let Some(p) = v.get("port").and_then(|p| p.as_u64()) {
                        break p as u16;
                    }
                }
                // Skip log lines like {"component":"portforward",...}
            }
            Ok(Err(e)) => {
                send_error_and_close(client_socket, &format!("VNC proxy read error: {e}")).await;
                let _ = child.kill().await;
                return;
            }
        }
    };

    info!("VNC proxy for {namespace}/{vm_name} listening on port {port}");

    // Give virtctl a moment to start listening
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    // Connect to the local TCP port
    let tcp = match TcpStream::connect(format!("127.0.0.1:{port}")).await {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to connect to VNC proxy port {port}: {e}");
            send_error_and_close(client_socket, &format!("Failed to connect to VNC: {e}")).await;
            let _ = child.kill().await;
            return;
        }
    };

    info!("TCP connected to VNC proxy port {port} for {namespace}/{vm_name}");

    let (tcp_read, tcp_write) = tcp.into_split();
    let mut tcp_read = tcp_read;
    let mut tcp_write = tcp_write;
    let (mut ws_write, mut ws_read) = client_socket.split();

    // NOTE: Do NOT send a JSON status message for VNC.
    // noVNC expects the first WebSocket message to be raw RFB protocol data
    // (e.g., "RFB 003.008\n"). Sending JSON would corrupt the handshake.

    // WebSocket → TCP (browser sends VNC client data)
    let ws_to_tcp = async {
        while let Some(Ok(msg)) = ws_read.next().await {
            match msg {
                Message::Binary(data) if tcp_write.write_all(&data).await.is_err() => {
                    break;
                }
                Message::Text(text) if tcp_write.write_all(text.as_bytes()).await.is_err() => {
                    break;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };

    // TCP → WebSocket (VNC server sends framebuffer data)
    let tcp_to_ws = async {
        let mut buf = [0u8; 16384];
        loop {
            match tcp_read.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if ws_write
                        .send(Message::Binary(Bytes::copy_from_slice(&buf[..n])))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    };

    tokio::select! { _ = ws_to_tcp => {}, _ = tcp_to_ws => {} }
    let _ = child.kill().await;
    info!("VNC console ended for {namespace}/{vm_name}");
}

async fn send_error_and_close(mut socket: WebSocket, message: &str) {
    warn!("Console error: {message}");
    let msg = serde_json::json!({"status": "error", "message": message});
    if let Ok(json) = serde_json::to_string(&msg) {
        let _ = socket.send(Message::Text(json.into())).await;
    }
    let _ = socket.close().await;
}
