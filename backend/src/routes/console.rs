// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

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
use kube::Client;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::sync::OnceCell;
use tracing::{error, info, warn};

use crate::middleware::cluster::ClusterContext;
use crate::routes::parse_vm_id_for_claims;
use crate::services::audit_service::AuditEntry;
use crate::services::auth_service::Claims;
use crate::services::console_service::ConsoleType;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ConsoleQuery {
    #[serde(rename = "type")]
    pub console_type: Option<String>,
}

/// `virtctl` presence is a static fact about the backend host, not something that
/// changes between console connections -- checked once (lazily, on the first VNC/serial
/// request) instead of on every connection, and logged loudly if missing so the failure
/// is visible at the first click rather than buried per-connection.
static VIRTCTL_AVAILABLE: OnceCell<bool> = OnceCell::const_new();

async fn virtctl_available() -> bool {
    *VIRTCTL_AVAILABLE
        .get_or_init(|| async {
            let available = Command::new("which")
                .arg("virtctl")
                .output()
                .await
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !available {
                error!("virtctl not found on server -- VNC and serial console access will fail");
            }
            available
        })
        .await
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
    // no-op for the serial/SSH console paths, which send no subprotocol at all.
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
        Some("ssh") => ConsoleType::Ssh,
        _ => ConsoleType::Serial,
    };

    let cluster_id = cluster.0.clone();
    ws.on_upgrade(move |socket| {
        handle_console(socket, namespace, name, console_type, claims, state, cluster_id)
    })
}

async fn handle_console(
    client_socket: WebSocket,
    namespace: String,
    vm_name: String,
    console_type: ConsoleType,
    claims: Claims,
    state: AppState,
    cluster_id: Option<String>,
) {
    info!("Console connected: {namespace}/{vm_name} ({console_type:?})");
    let started_at = std::time::Instant::now();

    // SSH talks straight to the guest (see `handle_ssh`) -- it needs neither `virtctl`
    // nor `--kubeconfig` args, so it's the first console type free of both dependencies.
    let needs_virtctl = !matches!(console_type, ConsoleType::Ssh);
    if needs_virtctl && !virtctl_available().await {
        send_error_and_close(client_socket, "virtctl not found on server").await;
        return;
    }

    audit_console_event(
        &state,
        &claims,
        "console.connected",
        &namespace,
        &vm_name,
        &console_type,
        101,
        None,
    )
    .await;

    match console_type.clone() {
        ConsoleType::Serial => {
            let kube_args = match state
                .console_service
                .virtctl_kubeconfig_args(cluster_id.as_deref())
                .await
            {
                Ok(args) => args,
                Err(e) => {
                    send_error_and_close(client_socket, &format!("Cluster config error: {e}"))
                        .await;
                    return;
                }
            };
            handle_serial(client_socket, &namespace, &vm_name, &kube_args).await;
        }
        ConsoleType::Vnc => {
            let kube_args = match state
                .console_service
                .virtctl_kubeconfig_args(cluster_id.as_deref())
                .await
            {
                Ok(args) => args,
                Err(e) => {
                    send_error_and_close(client_socket, &format!("Cluster config error: {e}"))
                        .await;
                    return;
                }
            };
            handle_vnc(client_socket, &namespace, &vm_name, &kube_args).await;
        }
        ConsoleType::Ssh => {
            let kube_client = match state.cluster_manager.get_client(cluster_id.as_deref()).await
            {
                Ok(c) => c,
                Err(e) => {
                    send_error_and_close(client_socket, &format!("Cluster config error: {e}"))
                        .await;
                    return;
                }
            };
            handle_ssh(client_socket, &namespace, &vm_name, kube_client).await;
        }
    }

    audit_console_event(
        &state,
        &claims,
        "console.disconnected",
        &namespace,
        &vm_name,
        &console_type,
        1000,
        Some(started_at.elapsed().as_millis() as i64),
    )
    .await;
}

#[allow(clippy::too_many_arguments)]
async fn audit_console_event(
    state: &AppState,
    claims: &Claims,
    action: &str,
    namespace: &str,
    vm_name: &str,
    console_type: &ConsoleType,
    status_code: u16,
    duration_ms: Option<i64>,
) {
    state
        .audit_service
        .log(AuditEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now(),
            username: claims.username.clone(),
            role: claims.role.clone(),
            action: action.to_string(),
            resource_type: "vm".to_string(),
            resource_id: format!("{namespace}/{vm_name}"),
            method: "WS".to_string(),
            path: format!("console?type={}", console_type.as_str()),
            status_code,
            request_id: None,
            duration_ms,
        })
        .await;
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

/// Trust-on-connect: we dial the exact pod-network IP we just resolved from the VMI's
/// own status for a VM we already hold namespace RBAC on, over cluster-internal traffic
/// -- not a host reached over any adversarial network path. No out-of-band channel exists
/// (yet) to pin the guest's host key in advance, so this accepts whatever key the guest
/// presents rather than rejecting every connection outright (the crate's default).
struct TrustOnConnectHandler;

impl russh::client::Handler for TrustOnConnectHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

/// SSH console: ephemeral Ed25519 keypair pushed into the guest's `authorized_keys` via
/// the existing GuestKit RPC channel (`guestkit.sshAuthorizeKey`), backend opens the real
/// SSH session itself and bridges the PTY over the WebSocket -- the private key never
/// leaves backend memory and the guest-side entry is revoked when the session ends.
async fn handle_ssh(client_socket: WebSocket, namespace: &str, vm_name: &str, client: Client) {
    let vmi = match crate::kube::virt::get_vmi(client.clone(), namespace, vm_name).await {
        Ok(Some(vmi)) => vmi,
        Ok(None) => {
            send_error_and_close(client_socket, "VM is not running").await;
            return;
        }
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to look up VM: {e}")).await;
            return;
        }
    };

    let ip = vmi
        .status
        .as_ref()
        .and_then(|s| s.interfaces.as_ref())
        .and_then(|ifaces| ifaces.iter().find_map(|i| i.ip_address.clone()));
    let Some(ip) = ip else {
        send_error_and_close(client_socket, "VM has no IP address yet -- try again shortly")
            .await;
        return;
    };

    let mut rng = russh::keys::ssh_key::rand_core::UnwrapErr(getrandom::SysRng);
    let private_key =
        match russh::keys::PrivateKey::random(&mut rng, russh::keys::Algorithm::Ed25519) {
            Ok(k) => k,
            Err(e) => {
                send_error_and_close(client_socket, &format!("Failed to generate session key: {e}"))
                    .await;
                return;
            }
        };
    let public_key_line = match private_key.public_key().to_openssh() {
        Ok(l) => l,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to encode session key: {e}"))
                .await;
            return;
        }
    };

    let conn_id = uuid::Uuid::new_v4().to_string();
    let marker = format!("ragnarok-session-{conn_id}");

    if let Err(e) = crate::kube::qga_exec::dispatch_guestkit_rpc(
        &client,
        namespace,
        vm_name,
        "guestkit.sshAuthorizeKey",
        serde_json::json!({"public_key": public_key_line, "ttl_secs": 900, "comment": marker}),
        &conn_id,
    )
    .await
    {
        send_error_and_close(
            client_socket,
            &format!("Guest agent not ready for SSH: {e}"),
        )
        .await;
        return;
    }

    // Revoke the ephemeral key on every exit path from here on, including an early
    // `return` below on a connect/auth/PTY failure -- fires on drop, not just at the
    // bottom of the function, so an abrupt disconnect still cleans up.
    let revoke_client = client.clone();
    let revoke_namespace = namespace.to_string();
    let revoke_vm_name = vm_name.to_string();
    let revoke_marker = marker.clone();
    let _revoke_guard = scopeguard::guard((), move |_| {
        tokio::spawn(async move {
            if let Err(e) = crate::kube::qga_exec::dispatch_guestkit_rpc(
                &revoke_client,
                &revoke_namespace,
                &revoke_vm_name,
                "guestkit.sshRevokeKey",
                serde_json::json!({"comment": revoke_marker}),
                &uuid::Uuid::new_v4().to_string(),
            )
            .await
            {
                warn!("Failed to revoke ephemeral SSH key for {revoke_namespace}/{revoke_vm_name}: {e}");
            }
        });
    });

    let config = Arc::new(russh::client::Config::default());
    let mut session = match russh::client::connect(config, (ip.as_str(), 22), TrustOnConnectHandler)
        .await
    {
        Ok(s) => s,
        Err(e) => {
            send_error_and_close(client_socket, &format!("SSH connect failed: {e}")).await;
            return;
        }
    };

    let key_with_alg = russh::keys::PrivateKeyWithHashAlg::new(Arc::new(private_key), None);
    match session.authenticate_publickey("root", key_with_alg).await {
        Ok(auth) if auth.success() => {}
        Ok(_) => {
            send_error_and_close(client_socket, "SSH authentication failed").await;
            return;
        }
        Err(e) => {
            send_error_and_close(client_socket, &format!("SSH authentication error: {e}")).await;
            return;
        }
    }

    let channel = match session.channel_open_session().await {
        Ok(c) => c,
        Err(e) => {
            send_error_and_close(client_socket, &format!("Failed to open SSH channel: {e}")).await;
            return;
        }
    };
    if let Err(e) = channel
        .request_pty(false, "xterm-256color", 80, 24, 0, 0, &[])
        .await
    {
        send_error_and_close(client_socket, &format!("Failed to request PTY: {e}")).await;
        return;
    }
    if let Err(e) = channel.request_shell(true).await {
        send_error_and_close(client_socket, &format!("Failed to start shell: {e}")).await;
        return;
    }

    let (mut ws_write, mut ws_read) = client_socket.split();
    let _ = ws_write
        .send(Message::Text(
            serde_json::json!({"status":"connected","vm":format!("{namespace}/{vm_name}"),"console_type":"Ssh"})
                .to_string()
                .into(),
        ))
        .await;

    let mut channel = channel;
    loop {
        tokio::select! {
            msg = ws_read.next() => {
                match msg {
                    Some(Ok(Message::Text(t))) => {
                        let _ = channel.data_bytes(Bytes::copy_from_slice(t.as_bytes())).await;
                    }
                    Some(Ok(Message::Binary(d))) => {
                        let _ = channel.data_bytes(d).await;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            chmsg = channel.wait() => {
                match chmsg {
                    Some(russh::ChannelMsg::Data { data }) | Some(russh::ChannelMsg::ExtendedData { data, .. }) => {
                        if ws_write.send(Message::Binary(data)).await.is_err() {
                            break;
                        }
                    }
                    Some(russh::ChannelMsg::Eof) | Some(russh::ChannelMsg::Close) | None => break,
                    _ => {}
                }
            }
        }
    }

    let _ = channel.close().await;
    info!("SSH console ended for {namespace}/{vm_name}");
}

async fn send_error_and_close(mut socket: WebSocket, message: &str) {
    warn!("Console error: {message}");
    let msg = serde_json::json!({"status": "error", "message": message});
    if let Ok(json) = serde_json::to_string(&msg) {
        let _ = socket.send(Message::Text(json.into())).await;
    }
    let _ = socket.close().await;
}
