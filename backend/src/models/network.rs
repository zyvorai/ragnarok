// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Network {
    pub name: String,
    pub namespace: String,
    pub network_type: NetworkType,
    pub cidr: Option<String>,
    pub vlan_id: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkType {
    Default,
    Cilium,
    Vlan,
    Bridge,
    Multus,
}

#[derive(Debug, Deserialize)]
pub struct AttachNetworkRequest {
    pub network_name: String,
    pub interface_name: Option<String>,
}
