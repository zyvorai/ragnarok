// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::intelligence::types::CopilotResponse;
use crate::zeus::types::{ZeusContext, ZeusMessageRow, ZeusSessionRow};

pub struct MemoryStore;

impl MemoryStore {
    pub async fn create_session(
        db: &DbPool,
        user_id: &str,
        agent_id: &str,
        context: &ZeusContext,
    ) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let ctx_json = serde_json::to_string(context).unwrap_or_else(|_| "{}".into());
        sqlx::query(
            "INSERT INTO zeus_sessions (id, user_id, agent_id, context_json, scope_json) VALUES (?, ?, ?, ?, '{}')",
        )
        .bind(&id)
        .bind(user_id)
        .bind(agent_id)
        .bind(&ctx_json)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(id)
    }

    pub async fn get_session(
        db: &DbPool,
        user_id: &str,
        session_id: &str,
    ) -> Result<ZeusSessionRow> {
        let row = sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT id, user_id, agent_id, context_json, created_at, updated_at FROM zeus_sessions WHERE id = ? AND user_id = ?",
        )
        .bind(session_id)
        .bind(user_id)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Session not found".into()))?;

        let context: ZeusContext = serde_json::from_str(&row.3).unwrap_or_default();
        Ok(ZeusSessionRow {
            id: row.0,
            user_id: row.1,
            agent_id: row.2,
            context,
            created_at: row.4,
            updated_at: row.5,
        })
    }

    pub async fn list_sessions(db: &DbPool, user_id: &str) -> Result<Vec<ZeusSessionRow>> {
        let rows = sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT id, user_id, agent_id, context_json, created_at, updated_at FROM zeus_sessions WHERE user_id = ? ORDER BY updated_at DESC LIMIT 50",
        )
        .bind(user_id)
        .fetch_all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let context: ZeusContext = serde_json::from_str(&r.3).unwrap_or_default();
                ZeusSessionRow {
                    id: r.0,
                    user_id: r.1,
                    agent_id: r.2,
                    context,
                    created_at: r.4,
                    updated_at: r.5,
                }
            })
            .collect())
    }

    pub async fn list_messages(db: &DbPool, session_id: &str) -> Result<Vec<ZeusMessageRow>> {
        let rows = sqlx::query_as::<_, (String, String, String, String, Option<String>, Option<String>, String)>(
            "SELECT id, session_id, role, content, response_json, agent_id, created_at FROM zeus_messages WHERE session_id = ? ORDER BY created_at",
        )
        .bind(session_id)
        .fetch_all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let response = r.4.as_ref().and_then(|s| serde_json::from_str(s).ok());
                ZeusMessageRow {
                    id: r.0,
                    session_id: r.1,
                    role: r.2,
                    content: r.3,
                    response,
                    agent_id: r.5,
                    created_at: r.6,
                }
            })
            .collect())
    }

    // 2 call sites (orchestrator.rs); a struct-of-args wrapper isn't worth it here.
    #[allow(clippy::too_many_arguments)]
    pub async fn append_message(
        db: &DbPool,
        session_id: &str,
        role: &str,
        content: &str,
        response: Option<&CopilotResponse>,
        agent_id: Option<&str>,
        provider_id: Option<&str>,
        model_id: Option<&str>,
    ) -> Result<()> {
        let id = Uuid::new_v4().to_string();
        let response_json = response.map(|r| serde_json::to_string(r).unwrap_or_default());

        sqlx::query(
            "INSERT INTO zeus_messages (id, session_id, role, content, response_json, agent_id, provider_id, model_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(session_id)
        .bind(role)
        .bind(content)
        .bind(&response_json)
        .bind(agent_id)
        .bind(provider_id)
        .bind(model_id)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        sqlx::query("UPDATE zeus_sessions SET updated_at = datetime('now') WHERE id = ?")
            .bind(session_id)
            .execute(db)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(())
    }
}
