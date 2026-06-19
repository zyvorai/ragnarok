// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use uuid::Uuid;

use crate::db::DbPool;
use crate::ecosystem::autonomous_ops::{execute_remediation, ExecuteRemediationRequest};
use crate::error::{AppError, Result};
use crate::intelligence::types::SuggestedAction;
use crate::middleware::cluster::ClusterContext;
use crate::routes::cluster_opt;
use crate::services::auth_service::Claims;
use crate::AppState;
use crate::zeus::types::{ActionStatus, ZeusActionRow};

pub struct ActionPipeline;

impl ActionPipeline {
    pub async fn create_from_suggestion(
        db: &DbPool,
        user_id: &str,
        session_id: Option<&str>,
        action: &SuggestedAction,
        title: &str,
        description: &str,
        rollback_safety: &str,
    ) -> Result<ZeusActionRow> {
        let id = Uuid::new_v4().to_string();
        let payload = serde_json::to_string(&action.params).unwrap_or_else(|_| "{}".into());

        sqlx::query(
            "INSERT INTO zeus_actions (id, session_id, user_id, action_type, title, description, payload_json, rollback_safety, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(session_id)
        .bind(user_id)
        .bind(&action.action_type)
        .bind(title)
        .bind(description)
        .bind(&payload)
        .bind(rollback_safety)
        .bind(ActionStatus::Pending.as_str())
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::get_action(db, user_id, &id).await
    }

    pub async fn list_pending(db: &DbPool, user_id: &str) -> Result<Vec<ZeusActionRow>> {
        Self::list_by_status(db, user_id, Some("pending")).await
    }

    pub async fn list_by_status(
        db: &DbPool,
        user_id: &str,
        status: Option<&str>,
    ) -> Result<Vec<ZeusActionRow>> {
        let rows = if let Some(st) = status {
            sqlx::query_as::<_, (String, Option<String>, String, String, String, String, String, String, String, Option<String>, Option<String>, Option<String>, String)>(
                "SELECT id, session_id, user_id, action_type, title, description, payload_json, rollback_safety, status, approved_by, executed_at, audit_json, created_at FROM zeus_actions WHERE user_id = ? AND status = ? ORDER BY created_at DESC LIMIT 100",
            )
            .bind(user_id)
            .bind(st)
            .fetch_all(db)
            .await
        } else {
            sqlx::query_as::<_, (String, Option<String>, String, String, String, String, String, String, String, Option<String>, Option<String>, Option<String>, String)>(
                "SELECT id, session_id, user_id, action_type, title, description, payload_json, rollback_safety, status, approved_by, executed_at, audit_json, created_at FROM zeus_actions WHERE user_id = ? ORDER BY created_at DESC LIMIT 100",
            )
            .bind(user_id)
            .fetch_all(db)
            .await
        }
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_action).collect())
    }

    pub async fn get_action(db: &DbPool, user_id: &str, id: &str) -> Result<ZeusActionRow> {
        let row = sqlx::query_as::<_, (String, Option<String>, String, String, String, String, String, String, String, Option<String>, Option<String>, Option<String>, String)>(
            "SELECT id, session_id, user_id, action_type, title, description, payload_json, rollback_safety, status, approved_by, executed_at, audit_json, created_at FROM zeus_actions WHERE id = ? AND user_id = ?",
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Action not found".into()))?;

        Ok(row_to_action(row))
    }

    pub async fn reject(db: &DbPool, user_id: &str, id: &str) -> Result<ZeusActionRow> {
        let action = Self::get_action(db, user_id, id).await?;
        if action.status != ActionStatus::Pending.as_str() {
            return Err(AppError::ValidationError("Action is not pending".into()));
        }
        sqlx::query("UPDATE zeus_actions SET status = ?, approved_by = ? WHERE id = ?")
            .bind(ActionStatus::Rejected.as_str())
            .bind(user_id)
            .bind(id)
            .execute(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Self::get_action(db, user_id, id).await
    }

    pub async fn approve_and_execute(
        state: &AppState,
        claims: &Claims,
        cluster: &ClusterContext,
        action_id: &str,
    ) -> Result<ZeusActionRow> {
        let user_id = &claims.sub;
        let action = Self::get_action(&state.db, user_id, action_id).await?;
        if action.status != ActionStatus::Pending.as_str() {
            return Err(AppError::ValidationError("Action is not pending".into()));
        }

        sqlx::query("UPDATE zeus_actions SET status = ?, approved_by = ? WHERE id = ?")
            .bind(ActionStatus::Approved.as_str())
            .bind(user_id)
            .bind(action_id)
            .execute(&state.db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let audit = match action.action_type.as_str() {
            "restart" | "start" | "stop" => {
                let vm_id = action
                    .payload
                    .get("vm_id")
                    .or_else(|| action.payload.get("vmId"))
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| {
                        action.payload.get("vm_name").and_then(|v| v.as_str()).map(String::from)
                    })
                    .unwrap_or_default();
                let namespace = action
                    .payload
                    .get("namespace")
                    .and_then(|v| v.as_str())
                    .map(String::from);

                let req = ExecuteRemediationRequest {
                    vm_id,
                    action: action.action_type.clone(),
                    namespace,
                };
                match execute_remediation(
                    state,
                    claims,
                    cluster_opt(cluster),
                    req,
                )
                .await
                {
                    Ok(row) => serde_json::json!({
                        "executed": row.status == "completed",
                        "detail": row.detail_json,
                        "execution_id": row.id
                    }),
                    Err(e) => serde_json::json!({ "executed": false, "error": e.to_string() }),
                }
            }
            "tool_invoke" => {
                let tool_id = action
                    .payload
                    .get("tool_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                serde_json::json!({
                    "executed": false,
                    "message": format!("Tool {} queued for manual execution via Agentic Platform", tool_id)
                })
            }
            _ => serde_json::json!({
                "executed": false,
                "message": format!("Action type {} recorded for audit; manual execution required", action.action_type)
            }),
        };

        let executed = audit.get("executed").and_then(|v| v.as_bool()) == Some(true);
        let status = if executed {
            ActionStatus::Executed.as_str()
        } else {
            ActionStatus::Failed.as_str()
        };
        let audit_str = audit.to_string();

        sqlx::query(
            "UPDATE zeus_actions SET status = ?, executed_at = datetime('now'), audit_json = ? WHERE id = ?",
        )
        .bind(status)
        .bind(&audit_str)
        .bind(action_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::get_action(&state.db, user_id, action_id).await
    }
}

fn row_to_action(
    r: (
        String,
        Option<String>,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
    ),
) -> ZeusActionRow {
    let payload: serde_json::Value = serde_json::from_str(&r.6).unwrap_or(serde_json::json!({}));
    let audit = r
        .11
        .as_ref()
        .and_then(|s| serde_json::from_str(s).ok());
    ZeusActionRow {
        id: r.0,
        session_id: r.1,
        user_id: r.2,
        action_type: r.3,
        title: r.4,
        description: r.5,
        payload,
        rollback_safety: r.7,
        status: r.8,
        approved_by: r.9,
        executed_at: r.10,
        audit,
        created_at: r.12,
    }
}
