// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::config::Config;
use crate::zeus::types::ZeusContext;

pub struct ContextResolver;

impl ContextResolver {
    pub fn resolve(
        config: &Config,
        cluster_id: Option<&str>,
        vm_id: Option<String>,
        incident_id: Option<String>,
        request_context: Option<ZeusContext>,
    ) -> ZeusContext {
        let mut ctx = request_context.unwrap_or_default();

        if ctx.cluster_id.is_none() {
            ctx.cluster_id = cluster_id.map(String::from);
        }

        if ctx.incident_id.is_none() {
            ctx.incident_id = incident_id;
        }

        if ctx.vm_id.is_none() {
            ctx.vm_id = vm_id.clone();
        }

        if ctx.namespace.is_none() || ctx.vm_name.is_none() {
            if let Some(ref vid) = vm_id.or(ctx.vm_id.clone()) {
                if let Some((ns, name)) = vid.split_once('/') {
                    if ctx.namespace.is_none() {
                        ctx.namespace = Some(ns.to_string());
                    }
                    if ctx.vm_name.is_none() {
                        ctx.vm_name = Some(name.to_string());
                    }
                } else if ctx.vm_name.is_none() {
                    ctx.vm_name = Some(vid.clone());
                    if ctx.namespace.is_none() {
                        ctx.namespace = Some(config.default_namespace.clone());
                    }
                }
            }
        }

        ctx
    }

    pub fn context_summary(ctx: &ZeusContext) -> String {
        let mut parts = Vec::new();
        if let Some(c) = &ctx.cluster_id {
            parts.push(format!("cluster={}", c));
        }
        if let Some(ns) = &ctx.namespace {
            parts.push(format!("namespace={}", ns));
        }
        if let Some(vm) = &ctx.vm_name {
            parts.push(format!("vm={}", vm));
        }
        if let Some(inc) = &ctx.incident_id {
            parts.push(format!("incident={}", inc));
        }
        if let Some(path) = &ctx.page_path {
            parts.push(format!("page={}", path));
        }
        if parts.is_empty() {
            "No specific context".to_string()
        } else {
            parts.join(", ")
        }
    }
}

impl Default for ZeusContext {
    fn default() -> Self {
        Self {
            cluster_id: None,
            namespace: None,
            vm_id: None,
            vm_name: None,
            incident_id: None,
            page_path: None,
        }
    }
}
