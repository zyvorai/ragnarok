// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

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
