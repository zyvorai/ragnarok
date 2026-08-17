// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use kube::api::{Api, ListParams};
use kube::Client;
use serde_json::Value;

use crate::error::{AppError, Result};

pub struct GitopsSyncService;

impl GitopsSyncService {
    /// Probe Flux or Argo CD and return a human-readable sync status string.
    pub async fn refresh_status(client: Client, tool: &str, repo_name: &str) -> Result<String> {
        match tool {
            "flux" => Self::flux_status(client, repo_name).await,
            "argocd" => Self::argocd_status(client, repo_name).await,
            other => Err(AppError::ValidationError(format!(
                "Unknown gitops tool '{}'",
                other
            ))),
        }
    }

    async fn flux_status(client: Client, name: &str) -> Result<String> {
        let api = Api::<kube::api::DynamicObject>::namespaced_with(
            client,
            "flux-system",
            &kube::api::ApiResource {
                group: "source.toolkit.fluxcd.io".to_string(),
                version: "v1".to_string(),
                api_version: "source.toolkit.fluxcd.io/v1".to_string(),
                kind: "GitRepository".to_string(),
                plural: "gitrepositories".to_string(),
            },
        );
        let list = api
            .list(&ListParams::default())
            .await
            .map_err(|e| map_gitops_err(e, "Flux"))?;

        let item = list
            .items
            .iter()
            .find(|o| o.metadata.name.as_deref() == Some(name))
            .or(list.items.first());

        Ok(status_from_conditions(item.map(|o| &o.data)))
    }

    async fn argocd_status(client: Client, name: &str) -> Result<String> {
        let api = Api::<kube::api::DynamicObject>::namespaced_with(
            client,
            "argocd",
            &kube::api::ApiResource {
                group: "argoproj.io".to_string(),
                version: "v1alpha1".to_string(),
                api_version: "argoproj.io/v1alpha1".to_string(),
                kind: "Application".to_string(),
                plural: "applications".to_string(),
            },
        );
        let list = api
            .list(&ListParams::default())
            .await
            .map_err(|e| map_gitops_err(e, "Argo CD"))?;

        let item = list
            .items
            .into_iter()
            .find(|o| o.metadata.name.as_deref() == Some(name));

        match item {
            Some(app) => {
                let sync = app
                    .data
                    .pointer("/status/sync/status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown");
                let health = app
                    .data
                    .pointer("/status/health/status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown");
                Ok(format!("sync={sync}, health={health}"))
            }
            None => Ok(format!(
                "Application '{}' not found in argocd namespace",
                name
            )),
        }
    }
}

fn status_from_conditions(data: Option<&Value>) -> String {
    let Some(data) = data else {
        return "no status".to_string();
    };
    if let Some(conds) = data
        .pointer("/status/conditions")
        .and_then(|c| c.as_array())
    {
        let parts: Vec<String> = conds
            .iter()
            .filter_map(|c| {
                let t = c.get("type")?.as_str()?;
                let s = c.get("status")?.as_str()?;
                Some(format!("{t}={s}"))
            })
            .collect();
        if !parts.is_empty() {
            return parts.join(", ");
        }
    }
    data.pointer("/status/conditions/0/message")
        .and_then(|m| m.as_str())
        .unwrap_or("ready")
        .to_string()
}

fn map_gitops_err(e: kube::Error, tool: &str) -> AppError {
    AppError::ValidationError(format!(
        "{} controller not reachable: {}. Install {} or check cluster connectivity.",
        tool, e, tool
    ))
}
