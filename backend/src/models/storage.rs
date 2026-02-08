use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Volume {
    pub name: String,
    pub namespace: String,
    pub size: String,
    pub storage_class: String,
    pub attached_to: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AttachVolumeRequest {
    pub volume_name: String,
    pub mount_path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVolumeRequest {
    pub name: String,
    pub size: String,
    pub storage_class: String,
}
