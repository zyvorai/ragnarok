// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmMetrics {
    pub vm_id: String,
    pub cpu_usage_percent: f64,
    pub memory_usage_bytes: u64,
    pub memory_total_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub network_rx_bytes: u64,
    pub network_tx_bytes: u64,
    pub timestamp: DateTime<Utc>,
    /// True when real metrics are unavailable and estimated values are returned
    #[serde(default)]
    pub is_estimated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterMetrics {
    pub total_vms: usize,
    pub running_vms: usize,
    pub total_cpu_cores: u32,
    pub total_memory_gb: u32,
    pub cpu_usage_percent: f64,
    pub memory_usage_percent: f64,
    pub timestamp: DateTime<Utc>,
    /// True when real metrics are unavailable and estimated values are returned
    #[serde(default)]
    pub is_estimated: bool,
}
