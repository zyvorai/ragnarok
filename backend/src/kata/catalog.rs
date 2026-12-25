// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Starting points for the create form, one per built-in pool.

use serde::Serialize;

use super::pools::builtin_pools;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub id: String,
    pub name: String,
    pub runtime_pool_ref: String,
    pub runtime_class: String,
    pub tee: String,
    pub image: String,
    pub command: Vec<String>,
    pub gpu_count: u32,
}

pub fn templates() -> Vec<Template> {
    builtin_pools()
        .into_iter()
        .map(|p| Template {
            id: p.name.clone(),
            name: p.display_name,
            runtime_pool_ref: p.name,
            runtime_class: p.runtime_class,
            tee: p.tee,
            image: if p.gpu {
                "nvidia/cuda:12.6.3-base-ubuntu24.04".into()
            } else {
                "busybox:1.37".into()
            },
            command: vec!["sleep".into(), "3600".into()],
            gpu_count: u32::from(p.gpu),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_template_per_builtin_pool() {
        assert_eq!(templates().len(), builtin_pools().len());
        assert!(templates().iter().any(|t| t.gpu_count == 1));
    }
}
