// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::time::Instant;

use reqwest::Client;

use crate::error::{AppError, Result};
use crate::zeus::providers::ProviderConfig;
use crate::zeus::types::{ChatMessage, ChatRequest, ChatResponse, ProviderHealth};

pub struct AnthropicProvider;

impl AnthropicProvider {
    fn base_url(config: &ProviderConfig) -> String {
        config
            .endpoint
            .as_deref()
            .unwrap_or("https://api.anthropic.com/v1")
            .trim_end_matches('/')
            .to_string()
    }

    fn to_anthropic_messages(messages: &[ChatMessage]) -> (Option<String>, Vec<serde_json::Value>) {
        let mut system = None;
        let mut out = Vec::new();
        for m in messages {
            if m.role == "system" {
                system = Some(m.content.clone());
            } else {
                out.push(serde_json::json!({
                    "role": if m.role == "assistant" { "assistant" } else { "user" },
                    "content": m.content
                }));
            }
        }
        (system, out)
    }

    pub async fn chat(config: &ProviderConfig, req: ChatRequest) -> Result<ChatResponse> {
        let api_key = config
            .api_key
            .as_ref()
            .ok_or_else(|| AppError::ValidationError("Anthropic API key required".into()))?;

        let client = Client::new();
        let (system, messages) = Self::to_anthropic_messages(&req.messages);
        let mut body = serde_json::json!({
            "model": req.model,
            "max_tokens": req.max_tokens,
            "messages": messages
        });
        if let Some(sys) = system {
            body["system"] = serde_json::Value::String(sys);
        }

        let resp = client
            .post(format!("{}/messages", Self::base_url(config)))
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("Anthropic request failed: {}", e)))?;

        if !resp.status().is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Internal(format!("Anthropic error: {}", text)));
        }

        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("Anthropic parse failed: {}", e)))?;

        let content = json["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();

        Ok(ChatResponse {
            content,
            model: req.model,
        })
    }

    pub async fn health_check(config: &ProviderConfig) -> Result<ProviderHealth> {
        let start = Instant::now();
        let req = ChatRequest {
            model: "claude-3-5-sonnet-20241022".to_string(),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: "ping".to_string(),
            }],
            max_tokens: 5,
            stream: false,
        };
        match Self::chat(config, req).await {
            Ok(_) => Ok(ProviderHealth {
                status: "healthy".to_string(),
                message: "Connection successful".to_string(),
                latency_ms: Some(start.elapsed().as_millis() as u64),
            }),
            Err(e) => Ok(ProviderHealth {
                status: "unhealthy".to_string(),
                message: e.to_string(),
                latency_ms: Some(start.elapsed().as_millis() as u64),
            }),
        }
    }
}
