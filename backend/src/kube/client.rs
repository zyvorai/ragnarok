use kube::{Client, Config};
use anyhow::Result;

/// Create a Kubernetes client
pub async fn create_client() -> Result<Client> {
    let config = Config::infer().await?;
    let client = Client::try_from(config)?;
    Ok(client)
}

/// Create a Kubernetes client with custom config path
pub async fn create_client_with_config(config_path: &str) -> Result<Client> {
    let config = Config::from_kubeconfig(&kube::config::KubeConfigOptions {
        path: Some(config_path.into()),
        ..Default::default()
    })
    .await?;
    let client = Client::try_from(config)?;
    Ok(client)
}
