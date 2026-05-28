// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Optional HTTP client to Aether control plane (composite deployments).

use serde::{Deserialize, Serialize};

#[derive(Clone, Default)]
pub struct AetherClient {
    base_url: Option<String>,
}

impl AetherClient {
    pub fn from_env() -> Self {
        Self {
            base_url: std::env::var("AETHER_URL")
                .ok()
                .filter(|s| !s.trim().is_empty()),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.base_url.is_some()
    }

    pub async fn health_reachable(&self) -> bool {
        let Some(ref base) = self.base_url else {
            return false;
        };
        let url = format!("{}/health", base.trim_end_matches('/'));
        let Ok(client) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(3))
            .build()
        else {
            return false;
        };
        match client.get(url).send().await {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompositeSpireSummary {
    pub enabled: bool,
    pub federation_ready: bool,
    pub federation_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositeStatus {
    pub ragnarok_version: String,
    pub aether_url_configured: bool,
    pub aether_reachable: bool,
    pub aether_dashboard_url: Option<String>,
    pub shared_data_dir: String,
    pub sovereign: crate::confidential::sovereign::SovereignConfig,
    pub spire: CompositeSpireSummary,
}

pub async fn composite_status(config: &crate::config::Config) -> CompositeStatus {
    let client = AetherClient::from_env();
    let aether_url_configured = client.is_configured();
    let aether_reachable = if aether_url_configured {
        client.health_reachable().await
    } else {
        false
    };
    let spire_status = crate::confidential::spire::status();

    CompositeStatus {
        ragnarok_version: env!("CARGO_PKG_VERSION").to_string(),
        aether_url_configured,
        aether_reachable,
        aether_dashboard_url: config.aether_dashboard_url.clone(),
        shared_data_dir: crate::confidential::data_dir().display().to_string(),
        sovereign: crate::confidential::sovereign::SovereignConfig::from_env(),
        spire: CompositeSpireSummary {
            enabled: spire_status.enabled,
            federation_ready: spire_status.federation_ready,
            federation_state: spire_status.federation_state,
        },
    }
}
