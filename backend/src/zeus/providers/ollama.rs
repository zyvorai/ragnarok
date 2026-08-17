// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::time::Instant;

use crate::error::Result;
use crate::zeus::providers::{openai::OpenAiProvider, ProviderConfig};
use crate::zeus::types::{ChatRequest, ChatResponse, ProviderHealth};

pub struct OllamaProvider;

impl OllamaProvider {
    pub async fn chat(config: &ProviderConfig, req: ChatRequest) -> Result<ChatResponse> {
        OpenAiProvider::chat(config, req).await
    }

    pub async fn health_check(config: &ProviderConfig) -> Result<ProviderHealth> {
        let start = Instant::now();
        let base = config
            .endpoint
            .as_deref()
            .unwrap_or("http://localhost:11434/v1");
        let client = reqwest::Client::new();
        match client
            .get(format!(
                "{}/models",
                base.trim_end_matches("/v1").trim_end_matches('/')
            ))
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => Ok(ProviderHealth {
                status: "healthy".to_string(),
                message: "Ollama reachable".to_string(),
                latency_ms: Some(start.elapsed().as_millis() as u64),
            }),
            Ok(r) => Ok(ProviderHealth {
                status: "unhealthy".to_string(),
                message: format!("Ollama returned {}", r.status()),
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
