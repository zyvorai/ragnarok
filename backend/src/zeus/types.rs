// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use serde::{Deserialize, Serialize};

use crate::intelligence::types::{
    CopilotResponse, ExplainableRecommendation, SuggestedAction,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Openai,
    Anthropic,
    Ollama,
    Custom,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Openai => "openai",
            Self::Anthropic => "anthropic",
            Self::Ollama => "ollama",
            Self::Custom => "custom",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "openai" => Some(Self::Openai),
            "anthropic" => Some(Self::Anthropic),
            "ollama" => Some(Self::Ollama),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ZeusAgentId {
    Auto,
    Architect,
    Devops,
    Kubernetes,
    Security,
    Sre,
    Cost,
    AiEngineer,
}

impl ZeusAgentId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Architect => "architect",
            Self::Devops => "devops",
            Self::Kubernetes => "kubernetes",
            Self::Security => "security",
            Self::Sre => "sre",
            Self::Cost => "cost",
            Self::AiEngineer => "ai_engineer",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "architect" => Self::Architect,
            "devops" => Self::Devops,
            "kubernetes" => Self::Kubernetes,
            "security" => Self::Security,
            "sre" => Self::Sre,
            "cost" => Self::Cost,
            "ai_engineer" => Self::AiEngineer,
            _ => Self::Auto,
        }
    }

    pub fn all_selectable() -> &'static [(&'static str, &'static str)] {
        &[
            ("auto", "Auto"),
            ("architect", "Architect"),
            ("devops", "DevOps"),
            ("kubernetes", "Kubernetes"),
            ("security", "Security"),
            ("sre", "SRE"),
            ("cost", "Cost"),
            ("ai_engineer", "AI Engineer"),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionStatus {
    Pending,
    Approved,
    Rejected,
    Executed,
    Failed,
}

impl ActionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Executed => "executed",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusProviderRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub endpoint: Option<String>,
    pub org_id: Option<String>,
    pub deployment_name: Option<String>,
    pub enabled: bool,
    pub created_by: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_masked: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusModelRow {
    pub id: String,
    pub provider_id: String,
    pub model_name: String,
    pub display_name: String,
    pub capabilities: Vec<String>,
    pub enabled: bool,
    pub is_default: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusContext {
    pub cluster_id: Option<String>,
    pub namespace: Option<String>,
    pub vm_id: Option<String>,
    pub vm_name: Option<String>,
    pub incident_id: Option<String>,
    pub page_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusSessionRow {
    pub id: String,
    pub user_id: String,
    pub agent_id: String,
    pub context: ZeusContext,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusMessageRow {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<serde_json::Value>,
    pub agent_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusActionRow {
    pub id: String,
    pub session_id: Option<String>,
    pub user_id: String,
    pub action_type: String,
    pub title: String,
    pub description: String,
    pub payload: serde_json::Value,
    pub rollback_safety: String,
    pub status: String,
    pub approved_by: Option<String>,
    pub executed_at: Option<String>,
    pub audit: Option<serde_json::Value>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub max_tokens: u32,
    pub stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub content: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderHealth {
    pub status: String,
    pub message: String,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusAskRequest {
    pub question: String,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub agent_id: Option<String>,
    #[serde(default)]
    pub vm_id: Option<String>,
    #[serde(default)]
    pub incident_id: Option<String>,
    #[serde(default)]
    pub context: Option<ZeusContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeusAskResponse {
    pub session_id: String,
    pub agent_id: String,
    pub provider_id: Option<String>,
    pub model_id: Option<String>,
    pub copilot: CopilotResponse,
    pub proposed_actions: Vec<ZeusActionRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProviderRequest {
    pub name: String,
    pub kind: String,
    pub endpoint: Option<String>,
    pub api_key: Option<String>,
    pub org_id: Option<String>,
    pub deployment_name: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub models: Vec<CreateModelRequest>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateModelRequest {
    pub model_name: String,
    pub display_name: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProviderRequest {
    pub name: Option<String>,
    pub endpoint: Option<String>,
    pub api_key: Option<String>,
    pub org_id: Option<String>,
    pub deployment_name: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingRulePreview {
    pub task: String,
    pub agent: String,
    pub preferred_models: Vec<String>,
}

pub fn actions_from_recommendations(
    user_id: &str,
    session_id: Option<&str>,
    recommendations: &[ExplainableRecommendation],
) -> Vec<(SuggestedAction, String, String, String)> {
    let mut out = Vec::new();
    for rec in recommendations {
        for action in &rec.actions {
            let rollback = format!("{:?}", rec.rollback_safety)
                .replace("LowRisk", "low_risk")
                .replace("MediumRisk", "medium_risk")
                .replace("HighRisk", "high_risk")
                .replace("Irreversible", "irreversible")
                .replace("Safe", "safe")
                .to_lowercase();
            out.push((
                action.clone(),
                rec.title.clone(),
                rec.why.clone(),
                rollback,
            ));
        }
    }
    let _ = user_id;
    let _ = session_id;
    out
}
