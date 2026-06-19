// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::zeus::agents::{all_agents, get_agent};
use crate::zeus::types::ZeusAgentId;

pub struct AgentRouter;

impl AgentRouter {
    pub fn resolve(user_agent: Option<&str>, question: &str) -> ZeusAgentId {
        if let Some(id) = user_agent {
            let parsed = ZeusAgentId::parse(id);
            if !matches!(parsed, ZeusAgentId::Auto) || id == "auto" {
                return parsed;
            }
        }

        let q = question.to_lowercase();
        let mut best: Option<(ZeusAgentId, usize)> = None;

        for agent in all_agents() {
            let score = agent
                .keywords
                .iter()
                .filter(|kw| q.contains(*kw))
                .count();
            if score > 0 {
                if best.as_ref().map(|(_, s)| score > *s).unwrap_or(true) {
                    best = Some((agent.id.clone(), score));
                }
            }
        }

        best.map(|(id, _)| id).unwrap_or(ZeusAgentId::Auto)
    }

    pub fn effective_agent(resolved: &ZeusAgentId) -> ZeusAgentId {
        if matches!(resolved, ZeusAgentId::Auto) {
            ZeusAgentId::Sre
        } else {
            resolved.clone()
        }
    }

    pub fn system_prompt(agent_id: &ZeusAgentId) -> &'static str {
        let effective = Self::effective_agent(agent_id);
        get_agent(&effective)
            .map(|a| a.system_prompt)
            .unwrap_or("You are Zeus, the intelligent operating layer of the platform. Use only provided hypotheses — never invent metrics.")
    }

    pub fn preferred_capabilities(agent_id: &ZeusAgentId) -> Vec<&'static str> {
        let effective = Self::effective_agent(agent_id);
        get_agent(&effective)
            .map(|a| a.preferred_capabilities.to_vec())
            .unwrap_or_else(|| vec!["fast"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_kubernetes_questions() {
        let agent = AgentRouter::resolve(None, "Why is this pod crashing in namespace prod?");
        assert!(matches!(agent, ZeusAgentId::Kubernetes));
    }

    #[test]
    fn routes_security_questions() {
        let agent = AgentRouter::resolve(None, "Show CVE vulnerabilities for production VMs");
        assert!(matches!(agent, ZeusAgentId::Security));
    }

    #[test]
    fn user_override_wins() {
        let agent = AgentRouter::resolve(Some("architect"), "restart pod");
        assert!(matches!(agent, ZeusAgentId::Architect));
    }
}
