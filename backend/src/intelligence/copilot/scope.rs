// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Parse investigation scope from Copilot questions.

use crate::intelligence::types::{InvestigationScope, InvestigationScopeKind};

pub fn parse_scope(
    question: &str,
    vm_id: Option<String>,
    incident_id: Option<String>,
    default_namespace: &str,
) -> InvestigationScope {
    if let Some(id) = incident_id {
        return InvestigationScope {
            kind: InvestigationScopeKind::Incident,
            vm_id: None,
            incident_id: Some(id),
            namespace: None,
            vm_name: None,
        };
    }

    if let Some(id) = vm_id {
        let (ns, name) = if let Some((ns, name)) = id.split_once('/') {
            (ns.to_string(), name.to_string())
        } else {
            (default_namespace.to_string(), id.clone())
        };
        return InvestigationScope {
            kind: InvestigationScopeKind::Vm,
            vm_id: Some(id),
            incident_id: None,
            namespace: Some(ns),
            vm_name: Some(name),
        };
    }

    // Heuristic: extract vm name from question
    let q = question.to_lowercase();
    for token in question.split_whitespace() {
        let t = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '/');
        if t.contains('/') {
            let parts: Vec<_> = t.split('/').collect();
            if parts.len() == 2 && parts[1].len() >= 2 {
                return InvestigationScope {
                    kind: InvestigationScopeKind::Vm,
                    vm_id: Some(t.to_string()),
                    incident_id: None,
                    namespace: Some(parts[0].to_string()),
                    vm_name: Some(parts[1].to_string()),
                };
            }
        } else if t.len() >= 3
            && !["why", "the", "is", "are", "slow", "what", "how"]
                .contains(&t.to_lowercase().as_str())
            && q.contains("slow")
            || q.contains("fail")
            || q.contains("crash")
        {
            return InvestigationScope {
                kind: InvestigationScopeKind::Vm,
                vm_id: Some(format!("{}/{}", default_namespace, t)),
                incident_id: None,
                namespace: Some(default_namespace.to_string()),
                vm_name: Some(t.to_string()),
            };
        }
    }

    InvestigationScope {
        kind: InvestigationScopeKind::Cluster,
        vm_id: None,
        incident_id: None,
        namespace: None,
        vm_name: None,
    }
}
