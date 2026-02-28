use kube::{Client, Config};
use anyhow::Result;

/// Create a Kubernetes client
pub async fn create_client() -> Result<Client> {
    let config = Config::infer().await?;
    let client = Client::try_from(config)?;
    Ok(client)
}
