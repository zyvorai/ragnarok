// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

mod anthropic;
mod ollama;
mod openai;

pub use anthropic::AnthropicProvider;
pub use ollama::OllamaProvider;
pub use openai::OpenAiProvider;

use crate::error::Result;
use crate::zeus::types::{ChatRequest, ChatResponse, ProviderHealth, ProviderKind};

#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub endpoint: Option<String>,
    pub api_key: Option<String>,
    pub org_id: Option<String>,
    pub deployment_name: Option<String>,
}

pub async fn chat(config: &ProviderConfig, req: ChatRequest) -> Result<ChatResponse> {
    match config.kind {
        ProviderKind::Anthropic => AnthropicProvider::chat(config, req).await,
        ProviderKind::Ollama => OllamaProvider::chat(config, req).await,
        ProviderKind::Openai | ProviderKind::Custom => OpenAiProvider::chat(config, req).await,
    }
}

pub async fn health_check(config: &ProviderConfig) -> Result<ProviderHealth> {
    match config.kind {
        ProviderKind::Anthropic => AnthropicProvider::health_check(config).await,
        ProviderKind::Ollama => OllamaProvider::health_check(config).await,
        ProviderKind::Openai | ProviderKind::Custom => OpenAiProvider::health_check(config).await,
    }
}
