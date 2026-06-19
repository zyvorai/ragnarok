// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::config::Config;
use crate::db::DbPool;
use crate::error::Result;
use crate::intelligence::copilot::CopilotOrchestrator;
use crate::intelligence::types::{CopilotResponse, IntelligenceLabel};
use crate::zeus::actions::ActionPipeline;
use crate::zeus::context::ContextResolver;
use crate::zeus::memory::MemoryStore;
use crate::zeus::providers;
use crate::zeus::registry::ProviderRegistry;
use crate::zeus::router::AgentRouter;
use crate::zeus::types::{
    actions_from_recommendations, ChatMessage, ChatRequest, ZeusAskRequest, ZeusAskResponse,
    ZeusAgentId,
};
use crate::AppState;

pub struct ZeusOrchestrator;

impl ZeusOrchestrator {
    pub async fn ask(
        state: &AppState,
        config: &Config,
        cluster_id: Option<&str>,
        user_id: &str,
        req: ZeusAskRequest,
    ) -> Result<ZeusAskResponse> {
        let ctx = ContextResolver::resolve(
            config,
            cluster_id,
            req.vm_id.clone(),
            req.incident_id.clone(),
            req.context.clone(),
        );

        let resolved_agent = AgentRouter::resolve(req.agent_id.as_deref(), &req.question);
        let agent_str = resolved_agent.as_str();

        let session_id = if let Some(ref sid) = req.session_id {
            MemoryStore::get_session(&state.db, user_id, sid).await?;
            sid.clone()
        } else {
            MemoryStore::create_session(&state.db, user_id, agent_str, &ctx).await?
        };

        let vm_id = ctx
            .vm_id
            .clone()
            .or_else(|| {
                ctx.namespace
                    .as_ref()
                    .zip(ctx.vm_name.as_ref())
                    .map(|(ns, name)| format!("{}/{}", ns, name))
            });

        let mut copilot = CopilotOrchestrator::ask(
            state,
            config,
            cluster_id,
            user_id,
            req.question.clone(),
            vm_id,
            ctx.incident_id.clone(),
        )
        .await?;

        let (provider_id, model_id, narrative) =
            Self::synthesize_narrative(state, config, &req.question, agent_str, &copilot).await;

        if narrative.is_some() {
            copilot.narrative = narrative;
            for rec in &mut copilot.recommendations {
                if rec.label == IntelligenceLabel::Heuristic {
                    rec.label = IntelligenceLabel::LlmAssisted;
                }
            }
        }

        copilot.session_id = Some(session_id.clone());

        MemoryStore::append_message(
            &state.db,
            &session_id,
            "user",
            &req.question,
            None,
            Some(agent_str),
            provider_id.as_deref(),
            model_id.as_deref(),
        )
        .await?;

        MemoryStore::append_message(
            &state.db,
            &session_id,
            "assistant",
            copilot.narrative.as_deref().unwrap_or("Analysis complete."),
            Some(&copilot),
            Some(agent_str),
            provider_id.as_deref(),
            model_id.as_deref(),
        )
        .await?;

        let mut proposed_actions = Vec::new();
        for (action, title, desc, rollback) in actions_from_recommendations(
            user_id,
            Some(&session_id),
            &copilot.recommendations,
        ) {
            let row = ActionPipeline::create_from_suggestion(
                &state.db,
                user_id,
                Some(&session_id),
                &action,
                &title,
                &desc,
                &rollback,
            )
            .await?;
            proposed_actions.push(row);
        }

        Ok(ZeusAskResponse {
            session_id,
            agent_id: agent_str.to_string(),
            provider_id,
            model_id,
            copilot,
            proposed_actions,
        })
    }

    async fn synthesize_narrative(
        state: &AppState,
        config: &Config,
        question: &str,
        agent_id: &str,
        copilot: &CopilotResponse,
    ) -> (Option<String>, Option<String>, Option<String>) {
        if copilot.hypotheses.is_empty() && copilot.recommendations.is_empty() {
            return (
                None,
                None,
                Some("No strong signals found — try scoping to a specific VM or incident.".to_string()),
            );
        }

        let agent = ZeusAgentId::parse(agent_id);
        let caps = AgentRouter::preferred_capabilities(&agent);
        let cap_refs: Vec<&str> = caps.iter().copied().collect();

        let resolved = ProviderRegistry::resolve_model_for_agent(
            &state.db,
            agent_id,
            &cap_refs,
        )
        .await
        .ok()
        .flatten();

        let Some((provider_id, model_id, model_name)) = resolved else {
            return (None, None, copilot.narrative.clone());
        };

        let provider_config = match ProviderRegistry::get_provider_config(
            &state.db,
            &provider_id,
            &config.jwt_secret,
        )
        .await
        {
            Ok(c) => c,
            Err(_) => return (None, None, copilot.narrative.clone()),
        };

        let summary: String = copilot
            .hypotheses
            .iter()
            .map(|h| format!("{}. {} ({:.0}%)", h.rank, h.cause, h.confidence * 100.0))
            .collect::<Vec<_>>()
            .join("\n");

        let context_line = ContextResolver::context_summary(&ContextResolver::resolve(
            config,
            None,
            copilot.scope.vm_id.clone(),
            copilot.scope.incident_id.clone(),
            None,
        ));

        let system = AgentRouter::system_prompt(&agent);
        let user_content = format!(
            "Context: {}\nQuestion: {}\n\nHypotheses:\n{}\n\nProvide a concise operational summary and next steps.",
            context_line, question, summary
        );

        let chat_req = ChatRequest {
            model: model_name,
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: system.to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: user_content,
                },
            ],
            max_tokens: 600,
            stream: false,
        };

        match providers::chat(&provider_config, chat_req).await {
            Ok(resp) => (
                Some(provider_id),
                Some(model_id),
                Some(resp.content),
            ),
            Err(_) => (None, None, copilot.narrative.clone()),
        }
    }

    pub async fn bootstrap(db: &DbPool, config: &Config) -> Result<()> {
        ProviderRegistry::bootstrap_from_env(db, config, "system").await
    }
}
