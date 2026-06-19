// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::time::Instant;

use reqwest::Client;

use crate::error::{AppError, Result};
use crate::zeus::providers::ProviderConfig;
use crate::zeus::types::{ChatRequest, ChatResponse, ProviderHealth};

pub struct OpenAiProvider;

impl OpenAiProvider {
    fn base_url(config: &ProviderConfig) -> String {
        config
            .endpoint
            .as_deref()
            .unwrap_or("https://api.openai.com/v1")
            .trim_end_matches('/')
            .to_string()
    }

    pub async fn chat(config: &ProviderConfig, req: ChatRequest) -> Result<ChatResponse> {
        let client = Client::new();
        let base = Self::base_url(config);
        let url = if config.kind == crate::zeus::types::ProviderKind::Openai
            && config.deployment_name.is_some()
        {
            format!(
                "{}/deployments/{}/chat/completions?api-version=2024-02-15-preview",
                base,
                config.deployment_name.as_ref().unwrap()
            )
        } else {
            format!("{}/chat/completions", base)
        };

        let mut request = client.post(&url).json(&serde_json::json!({
            "model": req.model,
            "messages": req.messages,
            "max_tokens": req.max_tokens,
            "stream": false
        }));

        if let Some(key) = &config.api_key {
            request = request.bearer_auth(key);
        }
        if let Some(org) = &config.org_id {
            request = request.header("OpenAI-Organization", org);
        }

        let resp = request
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("OpenAI request failed: {}", e)))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AppError::Internal(format!("OpenAI error: {}", body)));
        }

        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("OpenAI parse failed: {}", e)))?;

        let content = json["choices"][0]["message"]["content"]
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
            model: "gpt-4o-mini".to_string(),
            messages: vec![crate::zeus::types::ChatMessage {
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
