use crate::error::{AppError, Result};
use kube::Client;
use tracing::{info, warn};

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

    /// Check if console access is available for a VM
    pub async fn is_console_available(
        &self,
        namespace: &str,
        vm_name: &str,
    ) -> Result<bool> {
        info!("Checking console availability for VM {}/{}", namespace, vm_name);

        // Check if VMI exists (VM must be running)
        let vmi = crate::kube::virt::get_vmi(self.client.clone(), namespace, vm_name).await?;

        Ok(vmi.is_some())
    }

    /// Get console connection information
    /// In a full implementation, this would return WebSocket connection details
    pub async fn get_console_info(
        &self,
        namespace: &str,
        vm_name: &str,
        console_type: ConsoleType,
    ) -> Result<ConsoleInfo> {
        info!(
            "Getting console info for VM {}/{} (type: {:?})",
            namespace, vm_name, console_type
        );

        // Verify VM is running
        if !self.is_console_available(namespace, vm_name).await? {
            return Err(AppError::NotFound(format!(
                "VirtualMachineInstance not found for VM {}/{}. VM may not be running.",
                namespace, vm_name
            )));
        }

        // Build the subresource path
        let subresource_path = match console_type {
            ConsoleType::Vnc => "vnc",
            ConsoleType::Serial => "console",
        };

        Ok(ConsoleInfo {
            namespace: namespace.to_string(),
            vm_name: vm_name.to_string(),
            console_type,
            subresource_path: subresource_path.to_string(),
            available: true,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ConsoleInfo {
    pub namespace: String,
    pub vm_name: String,
    pub console_type: ConsoleType,
    pub subresource_path: String,
    pub available: bool,
}
