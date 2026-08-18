// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Dispatches GuestKit JSON-RPC calls (`guestkit.restartUnit`, `guestkit.collectSupportBundle`,
//! ...) into a running VM's guest agent, WITHOUT any new guest-side code or a companion
//! "agent-proxy" service. Ported from GuestKit's own reference host-side implementation
//! (`crates/zyvor-api/src/kubevirt_qga.rs` + `guest_agent_vm.rs::vm_guestkit_rpc`), adapted to
//! Ragnarok's own `kube` client and error types.
//!
//! KubeVirt exposes no `guest-exec` subresource, so the path is: find the VM's running
//! virt-launcher pod (a normal, RBAC-gated Kubernetes Pod) -> `pods/exec` a `virsh
//! qemu-agent-command` into its `compute` container -> that reaches libvirtd's QEMU guest-agent
//! (QGA) channel for the domain -> QGA's `guest-exec`/`guest-exec-status` verbs run a one-line
//! shell script inside the guest that pipes a base64 JSON-RPC request into `zyvor-guest-agent
//! rpc`, which forwards it over the agent's own local Unix socket to the exact same
//! `RequestHandler` that serves every other transport. Requires the real `qemu-guest-agent`
//! (already installed via cloud-init) to be connected; the GuestKit binary itself is never
//! touched by this path.

use base64::{engine::general_purpose::STANDARD, Engine};
use k8s_openapi::api::core::v1::Pod;
use kube::api::{Api, AttachParams, ListParams};
use kube::Client;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;

use crate::error::{AppError, Result};

const VIRT_LAUNCHER_CONTAINER: &str = "compute";
/// Protocol 1.3 replay-protection window: requests older than this are rejected by the
/// guest agent's own `enforce_security` check (see guestkit's `agent/handler.rs`).
const RPC_TTL_MS: u64 = 120_000;

#[derive(Debug, Clone)]
struct QgaExecResult {
    exit_code: i64,
    stdout: String,
    stderr: String,
}

/// KubeVirt/libvirt's domain naming convention for a VM's QEMU/libvirt object.
fn libvirt_domain(namespace: &str, name: &str) -> String {
    format!("{namespace}_{name}")
}

async fn find_virt_launcher_pod(client: &Client, namespace: &str, vm_name: &str) -> Result<String> {
    let pods: Api<Pod> = Api::namespaced(client.clone(), namespace);
    for label in [
        format!("kubevirt.io/vm={vm_name}"),
        format!("kubevirt.io/domain={vm_name}"),
        format!("vm.kubevirt.io/name={vm_name}"),
    ] {
        let lp = ListParams::default().labels(&label);
        if let Ok(list) = pods.list(&lp).await {
            if let Some(pod) = list
                .items
                .into_iter()
                .find(|p| p.status.as_ref().and_then(|s| s.phase.as_deref()) == Some("Running"))
            {
                return pod.metadata.name.clone().ok_or_else(|| {
                    AppError::Internal("virt-launcher pod missing name".to_string())
                });
            }
        }
    }
    Err(AppError::ValidationError(format!(
        "No running virt-launcher pod for VM {namespace}/{vm_name} -- is it running?"
    )))
}

async fn virsh_qga_raw(
    _client: &Client,
    namespace: &str,
    pod: &str,
    domain: &str,
    json_cmd: &str,
) -> Result<String> {
    // Deliberately NOT `client.clone()`: the passed-in client's connection pool is shared with
    // every other REST call this process makes (VM CRUD, CR patches, ...), and kube-rs's
    // exec() was observed to reuse an already-warm pooled HTTP/1.1 keep-alive connection for
    // the WebSocket upgrade -- which this cluster's API server (K8s 1.35.5) rejects with a 403
    // at the protocol-switch step, while a fresh dedicated connection (what kubectl/client-go
    // always uses for exec) succeeds. A brand-new Client per exec call sidesteps that entirely.
    let exec_client = Client::try_default()
        .await
        .map_err(|e| AppError::Internal(format!("build dedicated exec client: {e}")))?;
    let pods: Api<Pod> = Api::namespaced(exec_client, namespace);
    let ap = AttachParams {
        container: Some(VIRT_LAUNCHER_CONTAINER.into()),
        stdout: true,
        stderr: true,
        ..Default::default()
    };
    let cmd = vec![
        "virsh".to_string(),
        "--quiet".to_string(),
        "qemu-agent-command".to_string(),
        domain.to_string(),
        json_cmd.to_string(),
    ];
    let mut attached = pods
        .exec(pod, cmd, &ap)
        .await
        .map_err(|e| AppError::Internal(format!("exec virsh in {pod}: {e}")))?;

    let mut stdout = Vec::new();
    if let Some(mut out) = attached.stdout() {
        out.read_to_end(&mut stdout)
            .await
            .map_err(|e| AppError::Internal(format!("read qemu-agent stdout: {e}")))?;
    }
    let mut stderr = Vec::new();
    if let Some(mut err) = attached.stderr() {
        err.read_to_end(&mut stderr)
            .await
            .map_err(|e| AppError::Internal(format!("read qemu-agent stderr: {e}")))?;
    }
    if !stderr.is_empty() && stdout.is_empty() {
        return Err(AppError::Internal(format!(
            "qemu-agent-command failed: {}",
            String::from_utf8_lossy(&stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&stdout).into_owned())
}

async fn virsh_qga_json(
    client: &Client,
    namespace: &str,
    pod: &str,
    domain: &str,
    body: Value,
) -> Result<Value> {
    let json_cmd = serde_json::to_string(&body)
        .map_err(|e| AppError::Internal(format!("serialize QGA command: {e}")))?;
    let stdout = virsh_qga_raw(client, namespace, pod, domain, &json_cmd).await?;
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Err(AppError::Internal(
            "empty response from qemu-agent-command".to_string(),
        ));
    }
    serde_json::from_str(trimmed)
        .map_err(|e| AppError::Internal(format!("parse QGA response {trimmed}: {e}")))
}

async fn qga_available(client: &Client, namespace: &str, name: &str) -> bool {
    let domain = libvirt_domain(namespace, name);
    let pod = match find_virt_launcher_pod(client, namespace, name).await {
        Ok(pod) => pod,
        Err(e) => {
            tracing::warn!("guestkit qga_available: find_virt_launcher_pod failed: {e}");
            return false;
        }
    };
    let out = match virsh_qga_json(
        client,
        namespace,
        &pod,
        &domain,
        json!({"execute": "guest-ping"}),
    )
    .await
    {
        Ok(out) => out,
        Err(e) => {
            tracing::warn!("guestkit qga_available: virsh_qga_json failed: {e}");
            return false;
        }
    };
    out.get("return").is_some()
}

async fn qga_exec_shell(
    client: &Client,
    namespace: &str,
    name: &str,
    script: &str,
    timeout_secs: u64,
) -> Result<QgaExecResult> {
    let domain = libvirt_domain(namespace, name);
    let pod = find_virt_launcher_pod(client, namespace, name).await?;
    let exec_body = json!({
        "execute": "guest-exec",
        "arguments": {
            "path": "/bin/sh",
            "arg": ["-c", script],
            "capture-output": true,
            "env": []
        }
    });
    let resp = virsh_qga_json(client, namespace, &pod, &domain, exec_body).await?;
    let pid = resp
        .pointer("/return/pid")
        .and_then(|p| p.as_u64())
        .ok_or_else(|| AppError::Internal(format!("guest-exec missing pid: {resp}")))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs.max(5));
    loop {
        let status_body = json!({
            "execute": "guest-exec-status",
            "arguments": { "pid": pid }
        });
        let status = virsh_qga_json(client, namespace, &pod, &domain, status_body).await?;
        let ret = status
            .get("return")
            .ok_or_else(|| AppError::Internal(format!("guest-exec-status: {status}")))?;
        if ret.get("exited").and_then(|v| v.as_bool()) == Some(true) {
            let stdout = decode_b64_field(ret.get("out-data"));
            let stderr = decode_b64_field(ret.get("err-data"));
            let exit_code = ret.get("exitcode").and_then(|v| v.as_i64()).unwrap_or(1);
            return Ok(QgaExecResult {
                exit_code,
                stdout,
                stderr,
            });
        }
        if std::time::Instant::now() >= deadline {
            return Err(AppError::Internal(format!(
                "guest-exec pid {pid} timed out after {timeout_secs}s"
            )));
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
}

fn decode_b64_field(value: Option<&Value>) -> String {
    value
        .and_then(|v| v.as_str())
        .map(|s| {
            STANDARD
                .decode(s)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_else(|_| s.to_string())
        })
        .unwrap_or_default()
}

/// Build a protocol-1.3 JSON-RPC request -- `ts`/`ttl_ms`/`nonce` bound the replay window,
/// `idempotency_key` lets a retried call (e.g. our own action-request id) get the guest
/// agent's cached result instead of re-executing. GuestKit's own reference host-side caller
/// never populates these (confirmed by reading it); its guest-side handler enforces them
/// unconditionally when present, so this closes that gap on Ragnarok's side.
fn build_rpc_request(method: &str, params: Value, idempotency_key: &str) -> String {
    let req = json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params,
        "id": 1,
        "ts": chrono::Utc::now().to_rfc3339(),
        "ttl_ms": RPC_TTL_MS,
        "nonce": uuid::Uuid::new_v4().to_string(),
        "idempotency_key": idempotency_key,
    });
    STANDARD.encode(serde_json::to_vec(&req).unwrap_or_default())
}

fn parse_rpc_stdout(stdout: &str) -> Result<Value> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Err(AppError::Internal("empty guest rpc response".to_string()));
    }
    serde_json::from_str(trimmed)
        .map_err(|e| AppError::Internal(format!("parse guest rpc response: {e} -- {trimmed}")))
}

/// Invoke a GuestKit JSON-RPC method (`guestkit.restartUnit`, `guestkit.collectSupportBundle`,
/// ...) inside a running VM. `idempotency_key` should be a stable id for the calling action
/// request (e.g. its DB row id) so a retried dispatch is deduplicated by the guest agent
/// itself rather than re-executing.
pub async fn dispatch_guestkit_rpc(
    client: &Client,
    namespace: &str,
    name: &str,
    method: &str,
    params: Value,
    idempotency_key: &str,
) -> Result<Value> {
    if !qga_available(client, namespace, name).await {
        return Err(AppError::ValidationError(
            "QEMU guest agent not connected -- cannot dispatch to guest".to_string(),
        ));
    }

    let b64 = build_rpc_request(method, params, idempotency_key);
    let script = format!(
        "B64='{b64}'; AGENT=$(command -v zyvor-guest-agent 2>/dev/null || echo /usr/local/bin/zyvor-guest-agent); \
         echo \"$B64\" | base64 -d | \"$AGENT\" rpc 2>/dev/null"
    );

    let exec = qga_exec_shell(client, namespace, name, &script, 120).await?;
    if exec.exit_code != 0 {
        return Err(AppError::Internal(format!(
            "guest rpc failed (exit {}): {}",
            exec.exit_code,
            exec.stderr.trim()
        )));
    }

    let envelope = parse_rpc_stdout(&exec.stdout)?;
    if let Some(err) = envelope.get("error") {
        return Err(AppError::Internal(format!(
            "guest agent rejected call: {err}"
        )));
    }
    Ok(envelope.get("result").cloned().unwrap_or(Value::Null))
}
