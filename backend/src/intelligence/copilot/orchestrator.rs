// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! AI Ops Copilot orchestrator.

use crate::config::Config;
use crate::db::DbPool;
use crate::error::Result;
use crate::intelligence::collectors::collect_vm_signals;
use crate::intelligence::copilot::scope::parse_scope;
use crate::intelligence::engines::{ForecastEngine, HypothesisEngine};
use crate::intelligence::types::{CopilotResponse, InvestigationScopeKind};
use crate::AppState;
use uuid::Uuid;

pub struct CopilotOrchestrator;

impl CopilotOrchestrator {
    pub async fn ask(
        state: &AppState,
        config: &Config,
        cluster_id: Option<&str>,
        user_id: &str,
        question: String,
        vm_id: Option<String>,
        incident_id: Option<String>,
    ) -> Result<CopilotResponse> {
        let scope = parse_scope(
            &question,
            vm_id,
            incident_id,
            &config.default_namespace,
        );

        let mut trace = Vec::new();
        let mut signals = Vec::new();

        match scope.kind {
            InvestigationScopeKind::Vm => {
                if let (Some(ns), Some(name)) = (&scope.namespace, &scope.vm_name) {
                    let (vm_signals, vm_trace) =
                        collect_vm_signals(state, cluster_id, ns, name).await;
                    signals.extend(vm_signals);
                    trace.extend(vm_trace);
                }
            }
            InvestigationScopeKind::Cluster => {
                let forecast = ForecastEngine::forecast_cluster(&state.metrics_service).await?;
                for driver in &forecast.drivers {
                    signals.push(crate::intelligence::types::RawSignal {
                        cause: driver.clone(),
                        confidence: forecast.confidence,
                        evidence: vec![],
                        source: "forecast_engine".to_string(),
                    });
                }
                trace.push(crate::intelligence::types::InvestigationStep {
                    step: "cluster_forecast".to_string(),
                    status: "ok".to_string(),
                    summary: "Cluster capacity forecast evaluated".to_string(),
                    duration_ms: None,
                });
            }
            InvestigationScopeKind::Incident => {
                trace.push(crate::intelligence::types::InvestigationStep {
                    step: "incident_scope".to_string(),
                    status: "ok".to_string(),
                    summary: "Use incident graph endpoint for full correlation".to_string(),
                    duration_ms: None,
                });
            }
        }

        let hypotheses = HypothesisEngine::rank_signals(signals, 5);
        let mut recommendations = HypothesisEngine::hypotheses_to_recommendations(&hypotheses);

        if matches!(scope.kind, InvestigationScopeKind::Cluster) {
            if let Ok(forecast) =
                ForecastEngine::forecast_cluster(&state.metrics_service).await
            {
                recommendations.extend(forecast.recommendations);
            }
        }

        let narrative = try_llm_narrative(config, &question, &hypotheses).await;

        let session_id = persist_session(
            &state.db,
            user_id,
            &scope,
            &question,
            &hypotheses,
        )
        .await
        .ok();

        Ok(CopilotResponse {
            question,
            scope,
            hypotheses,
            recommendations,
            trace,
            narrative,
            session_id,
        })
    }
}

async fn try_llm_narrative(
    config: &Config,
    question: &str,
    hypotheses: &[crate::intelligence::types::Hypothesis],
) -> Option<String> {
    let api_key = config.openai_api_key.as_ref()?;
    if hypotheses.is_empty() {
        return Some("No strong hypotheses found — try scoping to a specific VM.".to_string());
    }

    let summary: String = hypotheses
        .iter()
        .map(|h| format!("{}. {} ({:.0}%)", h.rank, h.cause, h.confidence * 100.0))
        .collect::<Vec<_>>()
        .join("\n");

    let client = reqwest::Client::new();
    let base = config
        .openai_base_url
        .as_deref()
        .unwrap_or("https://api.openai.com/v1");
    let model = config
        .openai_model
        .as_deref()
        .unwrap_or("gpt-4o-mini");

    let body = serde_json::json!({
        "model": model,
        "messages": [
            {"role": "system", "content": "Summarize operational hypotheses for an SRE. Do not invent metrics. Only use provided hypotheses."},
            {"role": "user", "content": format!("Question: {}\n\nHypotheses:\n{}", question, summary)}
        ],
        "max_tokens": 400
    });

    let resp = client
        .post(format!("{}/chat/completions", base.trim_end_matches('/')))
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .ok()?;

    let json: serde_json::Value = resp.json().await.ok()?;
    json["choices"][0]["message"]["content"]
        .as_str()
        .map(String::from)
}

async fn persist_session(
    db: &DbPool,
    user_id: &str,
    scope: &crate::intelligence::types::InvestigationScope,
    question: &str,
    hypotheses: &[crate::intelligence::types::Hypothesis],
) -> Result<String> {
    let session_id = Uuid::new_v4().to_string();
    let scope_json = serde_json::to_string(scope).unwrap_or_default();
    sqlx::query(
        "INSERT INTO copilot_sessions (id, user_id, scope_json, created_at) VALUES (?, ?, ?, datetime('now'))",
    )
    .bind(&session_id)
    .bind(user_id)
    .bind(&scope_json)
    .execute(db)
    .await
    .map_err(|e| crate::error::AppError::Internal(format!("Copilot session: {}", e)))?;

    let msg_id = Uuid::new_v4().to_string();
    let response_json = serde_json::to_string(hypotheses).unwrap_or_default();
    sqlx::query(
        "INSERT INTO copilot_messages (id, session_id, role, content, response_json, created_at)
         VALUES (?, ?, 'user', ?, ?, datetime('now'))",
    )
    .bind(&msg_id)
    .bind(&session_id)
    .bind(question)
    .bind(&response_json)
    .execute(db)
    .await
    .map_err(|e| crate::error::AppError::Internal(format!("Copilot message: {}", e)))?;

    Ok(session_id)
}
