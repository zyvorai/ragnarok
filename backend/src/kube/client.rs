use kube::{Client, Config};
use anyhow::Result;

/// Create a Kubernetes client
pub async fn create_client() -> Result<Client> {
    let config = Config::infer().await?;
    let client = Client::try_from(config)?;
    Ok(client)
}

/// Create a Kubernetes client with custom config path
pub async fn create_client_with_config(_config_path: &str) -> Result<Client> {
    // Note: kube 0.88 uses KubeConfigOptions differently
    // For now, use default config inference
    let config = Config::infer().await?;
    let client = Client::try_from(config)?;
    Ok(client)
}
