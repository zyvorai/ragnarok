use crate::error::Result;
use kube::Client;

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
        let client = crate::kube::create_client().await?;
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Check if console access is available for a VM (VMI must exist = VM is running)
    pub async fn is_console_available(&self, namespace: &str, vm_name: &str) -> Result<bool> {
        let vmi = crate::kube::virt::get_vmi(self.client.clone(), namespace, vm_name).await?;
        Ok(vmi.is_some())
    }

    /// Get the KubeVirt subresource WebSocket URL for console access
    pub fn get_subresource_url(
        namespace: &str,
        vm_name: &str,
        console_type: &ConsoleType,
    ) -> Result<String> {
        crate::routes::validate_k8s_name(namespace, "Namespace")?;
        crate::routes::validate_k8s_name(vm_name, "VM name")?;
        let subresource = match console_type {
            ConsoleType::Serial => "console",
            ConsoleType::Vnc => "vnc",
        };
        Ok(format!(
            "/apis/subresources.kubevirt.io/v1/namespaces/{namespace}/virtualmachineinstances/{vm_name}/{subresource}"
        ))
    }
}
