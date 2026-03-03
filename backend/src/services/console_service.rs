use crate::error::Result;
use kube::Client;
use tracing::debug;

pub struct ConsoleService {
    client: Client,
}

#[derive(Debug, Clone)]
pub enum ConsoleType {
    Vnc,
    Serial,
}

impl ConsoleService {
    pub async fn new() -> Result<Self> {
        debug!("Initializing ConsoleService");
        let client = crate::kube::create_client().await?;
        debug!("ConsoleService initialized successfully");
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Check if console access is available for a VM (VMI must exist = VM is running)
    pub async fn is_console_available(&self, namespace: &str, vm_name: &str) -> Result<bool> {
        debug!("Checking console availability for VM {namespace}/{vm_name}");
        let vmi = crate::kube::virt::get_vmi(self.client.clone(), namespace, vm_name).await?;
        let available = vmi.is_some();
        debug!("Console availability for {namespace}/{vm_name}: {available}");
        Ok(available)
    }

    /// Get the KubeVirt subresource WebSocket URL for console access
    pub fn get_subresource_url(
        namespace: &str,
        vm_name: &str,
        console_type: &ConsoleType,
    ) -> String {
        let subresource = match console_type {
            ConsoleType::Serial => "console",
            ConsoleType::Vnc => "vnc",
        };
        let url = format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{namespace}/virtualmachineinstances/{vm_name}/{subresource}"
        );
        tracing::debug!("Console subresource URL: {}", url);
        url
    }
}
