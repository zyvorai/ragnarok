// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Native reimplementation of GuestKit's reference `zyvor-api` push endpoints
//! (`register` / `heartbeat` / `report`) against Ragnarok's own SQL database,
//! plus the restart-unit / support-bundle remediation-request queue.
//!
//! Wire contract (request/response shapes, route paths, unauthenticated
//! heartbeat/report) is dictated by the shipped `zyvor-guest-agent` binary
//! (`guestkit/src/agent/transport/zeus_push.rs`), which we bake in unmodified
//! -- this service exists to be a compatible server for that exact client,
//! not to define its own contract.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use crate::config::Config;
use crate::db::DbPool;
use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};

pub struct GuestkitAgentService {
    db: DbPool,
}

/// Result of a successful `register()` call.
pub struct RegisterResult {
    pub agent_id: String,
    /// Shown to the caller once, same UX as the bootstrap token -- the agent must
    /// persist it locally and send it as `X-Agent-Secret` on every subsequent
    /// heartbeat/report call.
    pub agent_secret: String,
}

fn generate_agent_secret() -> String {
    let mut bytes = [0u8; 32];
    bytes[..16].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    bytes[16..].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

impl GuestkitAgentService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    /// Mirrors upstream `enforce_agent_bootstrap`: if a token is configured, it must match;
    /// if none is configured, registration is open (fine for a closed test cluster).
    pub fn check_bootstrap_token(config: &Config, provided: Option<&str>) -> Result<()> {
        match &config.guestkit_bootstrap_token {
            Some(expected) => {
                if provided.unwrap_or("") != expected {
                    Err(AppError::AuthError(
                        "invalid or missing bootstrap token".to_string(),
                    ))
                } else {
                    Ok(())
                }
            }
            None => Ok(()),
        }
    }

    /// Register (or re-register) a guest agent. Re-registration for an already-known
    /// `(namespace, vm_name)` reuses the existing agent_id rather than minting a new one,
    /// so FK rows in `guestkit_agent_state`/`guestkit_action_requests` stay attached.
    pub async fn register(
        &self,
        hostname: &str,
        agent_version: &str,
        namespace: Option<&str>,
        vm_name: Option<&str>,
    ) -> Result<RegisterResult> {
        let ns = namespace.unwrap_or("");
        let vm = vm_name.unwrap_or("");

        if !ns.is_empty() && !vm.is_empty() {
            let existing: Option<String> = sqlx::query_scalar(
                "SELECT id FROM guestkit_agents WHERE namespace = ? AND vm_name = ?",
            )
            .bind(ns)
            .bind(vm)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to look up guest agent: {e}")))?;

            if let Some(existing_id) = existing {
                sqlx::query(
                    "UPDATE guestkit_agents SET hostname = ?, agent_version = ?, last_seen_at = datetime('now') WHERE id = ?",
                )
                .bind(hostname)
                .bind(agent_version)
                .bind(&existing_id)
                .execute(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to update guest agent: {e}")))?;
                let agent_secret = self.ensure_agent_secret(&existing_id).await?;
                return Ok(RegisterResult {
                    agent_id: existing_id,
                    agent_secret,
                });
            }
        }

        let agent_id = if hostname.is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            format!(
                "{}-{}",
                hostname.replace('.', "-"),
                uuid::Uuid::new_v4()
                    .to_string()
                    .split('-')
                    .next()
                    .unwrap_or("id")
            )
        };
        let agent_secret = generate_agent_secret();

        sqlx::query(
            "INSERT INTO guestkit_agents (id, namespace, vm_name, hostname, agent_version, agent_secret, registered_at, last_seen_at)
             VALUES (?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))",
        )
        .bind(&agent_id)
        .bind(ns)
        .bind(vm)
        .bind(hostname)
        .bind(agent_version)
        .bind(&agent_secret)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to register guest agent: {e}")))?;

        Ok(RegisterResult {
            agent_id,
            agent_secret,
        })
    }

    /// Fetch the stored secret for `agent_id`, generating and persisting one if the row
    /// predates this feature (re-registration of an already-known agent).
    async fn ensure_agent_secret(&self, agent_id: &str) -> Result<String> {
        let existing: Option<String> =
            sqlx::query_scalar("SELECT agent_secret FROM guestkit_agents WHERE id = ?")
                .bind(agent_id)
                .fetch_optional(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to look up agent secret: {e}")))?
                .flatten();
        if let Some(secret) = existing {
            return Ok(secret);
        }
        let secret = generate_agent_secret();
        sqlx::query("UPDATE guestkit_agents SET agent_secret = ? WHERE id = ?")
            .bind(&secret)
            .bind(agent_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to store agent secret: {e}")))?;
        Ok(secret)
    }

    /// Verify the `X-Agent-Secret` header on a heartbeat/report call. Agents with no stored
    /// secret (registered before this feature shipped) are rejected -- secure by default,
    /// forces re-registration rather than grandfathering in the previously-open behavior.
    pub async fn verify_agent_secret(&self, agent_id: &str, provided: Option<&str>) -> Result<bool> {
        let stored: Option<String> =
            sqlx::query_scalar("SELECT agent_secret FROM guestkit_agents WHERE id = ?")
                .bind(agent_id)
                .fetch_optional(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to look up agent secret: {e}")))?
                .flatten();
        Ok(match (stored, provided) {
            (Some(expected), Some(given)) => expected == given,
            _ => false,
        })
    }

    /// `(namespace, vm_name, agent_version)` for a known agent_id, if any.
    pub async fn agent_vm(&self, agent_id: &str) -> Result<Option<(String, String, String)>> {
        let row: Option<(String, String, String)> = sqlx::query_as(
            "SELECT namespace, vm_name, agent_version FROM guestkit_agents WHERE id = ?",
        )
        .bind(agent_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to look up guest agent: {e}")))?;
        Ok(row)
    }

    pub async fn store_heartbeat(&self, agent_id: &str, body: &serde_json::Value) -> Result<()> {
        self.touch(agent_id).await?;
        sqlx::query(
            "INSERT INTO guestkit_agent_state (agent_id, heartbeat_json, updated_at) VALUES (?, ?, datetime('now'))
             ON CONFLICT(agent_id) DO UPDATE SET heartbeat_json = excluded.heartbeat_json, updated_at = excluded.updated_at",
        )
        .bind(agent_id)
        .bind(body.to_string())
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to store heartbeat: {e}")))?;
        Ok(())
    }

    pub async fn store_report(&self, agent_id: &str, body: &serde_json::Value) -> Result<()> {
        self.touch(agent_id).await?;
        sqlx::query(
            "INSERT INTO guestkit_agent_state (agent_id, report_json, updated_at) VALUES (?, ?, datetime('now'))
             ON CONFLICT(agent_id) DO UPDATE SET report_json = excluded.report_json, updated_at = excluded.updated_at",
        )
        .bind(agent_id)
        .bind(body.to_string())
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to store report: {e}")))?;
        Ok(())
    }

    async fn touch(&self, agent_id: &str) -> Result<()> {
        sqlx::query("UPDATE guestkit_agents SET last_seen_at = datetime('now') WHERE id = ?")
            .bind(agent_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update guest agent: {e}")))?;
        Ok(())
    }

    /// Combined agent + latest heartbeat/report state, for the VM-detail UI.
    pub async fn get_state(&self, namespace: &str, vm_name: &str) -> Result<Option<AgentState>> {
        let row: Option<AgentStateRow> = sqlx::query_as(
            "SELECT a.id, a.hostname, a.agent_version, a.registered_at, a.last_seen_at,
                    s.heartbeat_json, s.report_json
             FROM guestkit_agents a
             LEFT JOIN guestkit_agent_state s ON s.agent_id = a.id
             WHERE a.namespace = ? AND a.vm_name = ?",
        )
        .bind(namespace)
        .bind(vm_name)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load guest agent state: {e}")))?;

        Ok(row.map(|r| AgentState {
            agent_id: r.id,
            hostname: r.hostname,
            agent_version: r.agent_version,
            registered_at: r.registered_at,
            last_seen_at: r.last_seen_at,
            heartbeat: r.heartbeat_json.and_then(|s| serde_json::from_str(&s).ok()),
            report: r.report_json.and_then(|s| serde_json::from_str(&s).ok()),
        }))
    }

    // ── Remediation action requests ──

    pub async fn create_action_request(
        &self,
        agent_id: &str,
        action: &str,
        params: &serde_json::Value,
        requested_by: &str,
        requires_approval: bool,
    ) -> Result<ActionRequest> {
        let id = uuid::Uuid::new_v4().to_string();
        let status = if requires_approval {
            "pending"
        } else {
            "approved"
        };
        sqlx::query(
            "INSERT INTO guestkit_action_requests (id, agent_id, action, params_json, status, requested_by, requested_at)
             VALUES (?, ?, ?, ?, ?, ?, datetime('now'))",
        )
        .bind(&id)
        .bind(agent_id)
        .bind(action)
        .bind(params.to_string())
        .bind(status)
        .bind(requested_by)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create action request: {e}")))?;

        Ok(ActionRequest {
            id,
            agent_id: agent_id.to_string(),
            action: action.to_string(),
            params: params.clone(),
            status: status.to_string(),
            requested_by: requested_by.to_string(),
            decided_by: None,
        })
    }

    pub async fn decide_action_request(
        &self,
        id: &str,
        approve: bool,
        decided_by: &str,
    ) -> Result<()> {
        let status = if approve { "approved" } else { "rejected" };
        let result = sqlx::query(
            "UPDATE guestkit_action_requests SET status = ?, decided_by = ?, decided_at = datetime('now')
             WHERE id = ? AND status = 'pending'",
        )
        .bind(status)
        .bind(decided_by)
        .bind(id)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to decide action request: {e}")))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(
                "Action request not found or already decided".to_string(),
            ));
        }
        Ok(())
    }

    /// Full detail for one action request, plus its target VM's namespace/name, for dispatch.
    pub async fn get_action_request(&self, id: &str) -> Result<Option<DispatchableAction>> {
        let row: Option<DispatchableAction> = sqlx::query_as(
            "SELECT r.id, r.agent_id, a.namespace, a.vm_name, r.action, r.params_json, r.status
             FROM guestkit_action_requests r
             JOIN guestkit_agents a ON a.id = r.agent_id
             WHERE r.id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load action request: {e}")))?;
        Ok(row)
    }

    /// Record the outcome of an actually-dispatched action (`completed` or `failed`).
    pub async fn mark_action_result(
        &self,
        id: &str,
        status: &str,
        result: &serde_json::Value,
    ) -> Result<()> {
        sqlx::query("UPDATE guestkit_action_requests SET status = ?, result_json = ? WHERE id = ?")
            .bind(status)
            .bind(result.to_string())
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to record action result: {e}")))?;
        Ok(())
    }

    pub async fn list_action_audit(&self, limit: i64) -> Result<Vec<ActionAuditEntry>> {
        let rows: Vec<ActionAuditEntry> = sqlx::query_as(
            "SELECT r.id, r.agent_id, a.namespace, a.vm_name, r.action, r.status,
                    r.requested_by, r.requested_at, r.decided_by, r.decided_at
             FROM guestkit_action_requests r
             JOIN guestkit_agents a ON a.id = r.agent_id
             ORDER BY r.requested_at DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list action audit: {e}")))?;
        Ok(rows)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentState {
    pub agent_id: String,
    pub hostname: String,
    pub agent_version: String,
    pub registered_at: String,
    pub last_seen_at: Option<String>,
    pub heartbeat: Option<serde_json::Value>,
    pub report: Option<serde_json::Value>,
}

#[derive(sqlx::FromRow)]
struct AgentStateRow {
    id: String,
    hostname: String,
    agent_version: String,
    registered_at: String,
    last_seen_at: Option<String>,
    heartbeat_json: Option<String>,
    report_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRequest {
    pub id: String,
    pub agent_id: String,
    pub action: String,
    pub params: serde_json::Value,
    pub status: String,
    pub requested_by: String,
    pub decided_by: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DispatchableAction {
    pub id: String,
    pub agent_id: String,
    pub namespace: String,
    pub vm_name: String,
    pub action: String,
    #[sqlx(rename = "params_json")]
    pub params_json: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ActionAuditEntry {
    pub id: String,
    pub agent_id: String,
    pub namespace: String,
    pub vm_name: String,
    pub action: String,
    pub status: String,
    pub requested_by: String,
    pub requested_at: String,
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
}
