// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use anyhow::Result;
use kube::config::KubeConfigOptions;
use kube::{Client, Config};
use std::path::Path;

/// Create a Kubernetes client using the configured path or default inference
pub async fn create_client() -> Result<Client> {
    match std::env::var("KUBE_CONFIG_PATH") {
        Ok(path) if !path.is_empty() => create_client_from_path(&path).await,
        _ => {
            let config = Config::infer().await?;
            Ok(Client::try_from(config)?)
        }
    }
}

/// Create a client from a kubeconfig file on disk.
pub async fn create_client_from_path(path: impl AsRef<Path>) -> Result<Client> {
    let path = path.as_ref();
    tracing::info!("Using kubeconfig from: {}", path.display());
    let kubeconfig = kube::config::Kubeconfig::read_from(path)?;
    let config = Config::from_custom_kubeconfig(kubeconfig, &KubeConfigOptions::default()).await?;
    Ok(Client::try_from(config)?)
}
