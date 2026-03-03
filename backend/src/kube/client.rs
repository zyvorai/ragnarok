use anyhow::Result;
use kube::config::KubeConfigOptions;
use kube::{Client, Config};

/// Create a Kubernetes client using the configured path or default inference
pub async fn create_client() -> Result<Client> {
    tracing::debug!("Creating Kubernetes client...");
    let config = match std::env::var("KUBE_CONFIG_PATH") {
        Ok(path) if !path.is_empty() => {
            tracing::info!("Using kubeconfig from: {}", path);
            let kubeconfig = kube::config::Kubeconfig::read_from(&path)?;
            Config::from_custom_kubeconfig(kubeconfig, &KubeConfigOptions::default()).await?
        }
        _ => {
            tracing::debug!("No KUBE_CONFIG_PATH set, inferring kube config");
            Config::infer().await?
        }
    };
    tracing::debug!("Kubernetes API server: {}", config.cluster_url);
    tracing::debug!("Building Kubernetes client from config");
    let client = Client::try_from(config)?;
    tracing::info!("Kubernetes client initialized successfully");
    Ok(client)
}
