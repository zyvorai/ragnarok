// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::zeus::types::{RoutingRulePreview, ZeusAgentId};

pub struct AgentDefinition {
    pub id: ZeusAgentId,
    pub name: &'static str,
    pub system_prompt: &'static str,
    pub keywords: &'static [&'static str],
    pub preferred_capabilities: &'static [&'static str],
}

pub fn all_agents() -> Vec<AgentDefinition> {
    vec![
        AgentDefinition {
            id: ZeusAgentId::Architect,
            name: "Zeus Architect",
            system_prompt: "You are Zeus Architect, an autonomous infrastructure engineer and cloud architect. Design scalable, secure infrastructure. Use only provided hypotheses and evidence — never invent metrics.",
            keywords: &["design", "architecture", "infrastructure", "terraform", "vpc", "network topology", "high availability"],
            preferred_capabilities: &["long_context", "code"],
        },
        AgentDefinition {
            id: ZeusAgentId::Devops,
            name: "Zeus DevOps",
            system_prompt: "You are Zeus DevOps, a CI/CD and deployment specialist. Focus on pipelines, releases, and automation. Use only provided hypotheses — never invent metrics.",
            keywords: &["ci/cd", "pipeline", "deploy", "release", "jenkins", "github actions", "ansible"],
            preferred_capabilities: &["code", "fast"],
        },
        AgentDefinition {
            id: ZeusAgentId::Kubernetes,
            name: "Zeus Kubernetes",
            system_prompt: "You are Zeus Kubernetes, a cluster operator. Manage pods, namespaces, nodes, and workloads. Use only provided hypotheses — never invent metrics.",
            keywords: &["kubernetes", "k8s", "pod", "namespace", "node", "deployment", "cluster", "container"],
            preferred_capabilities: &["code"],
        },
        AgentDefinition {
            id: ZeusAgentId::Security,
            name: "Zeus Security",
            system_prompt: "You are Zeus Security, a security analyst. Analyze threats, CVEs, compliance, and hardening. Use only provided hypotheses — never invent metrics.",
            keywords: &["security", "cve", "vulnerability", "threat", "compliance", "attestation", "confidential"],
            preferred_capabilities: &["security", "long_context"],
        },
        AgentDefinition {
            id: ZeusAgentId::Sre,
            name: "Zeus SRE",
            system_prompt: "You are Zeus SRE, an incident response and reliability engineer. Focus on outages, SLOs, and remediation. Use only provided hypotheses — never invent metrics.",
            keywords: &["incident", "outage", "slo", "latency", "error rate", "on-call", "postmortem", "degraded"],
            preferred_capabilities: &["long_context"],
        },
        AgentDefinition {
            id: ZeusAgentId::Cost,
            name: "Zeus Cost Optimizer",
            system_prompt: "You are Zeus Cost Optimizer, a FinOps specialist. Analyze cloud costs and right-sizing. Use only provided hypotheses — never invent metrics.",
            keywords: &["cost", "billing", "finops", "expensive", "right-size", "budget", "savings"],
            preferred_capabilities: &["fast"],
        },
        AgentDefinition {
            id: ZeusAgentId::AiEngineer,
            name: "Zeus AI Engineer",
            system_prompt: "You are Zeus AI Engineer, an LLM deployment and inference specialist. Use only provided hypotheses — never invent metrics.",
            keywords: &["llm", "inference", "model", "gpu", "vllm", "ollama", "embedding"],
            preferred_capabilities: &["code"],
        },
    ]
}

pub fn get_agent(id: &ZeusAgentId) -> Option<AgentDefinition> {
    all_agents().into_iter().find(|a| a.id == *id)
}

pub fn routing_preview() -> Vec<RoutingRulePreview> {
    vec![
        RoutingRulePreview {
            task: "Infrastructure design".into(),
            agent: "Architect".into(),
            preferred_models: vec!["Claude".into(), "GPT".into()],
        },
        RoutingRulePreview {
            task: "CI/CD & deployment".into(),
            agent: "DevOps".into(),
            preferred_models: vec!["GPT".into(), "Claude".into()],
        },
        RoutingRulePreview {
            task: "Kubernetes operations".into(),
            agent: "Kubernetes".into(),
            preferred_models: vec!["GPT".into(), "Claude".into()],
        },
        RoutingRulePreview {
            task: "Security analysis".into(),
            agent: "Security".into(),
            preferred_models: vec!["GPT".into()],
        },
        RoutingRulePreview {
            task: "Incident response".into(),
            agent: "SRE".into(),
            preferred_models: vec!["Claude".into()],
        },
        RoutingRulePreview {
            task: "Cost optimization".into(),
            agent: "Cost".into(),
            preferred_models: vec!["GPT".into()],
        },
        RoutingRulePreview {
            task: "LLM & inference".into(),
            agent: "AI Engineer".into(),
            preferred_models: vec!["GPT".into()],
        },
        RoutingRulePreview {
            task: "Fast local responses".into(),
            agent: "Auto".into(),
            preferred_models: vec!["Ollama / Llama".into()],
        },
    ]
}
