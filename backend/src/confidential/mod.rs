// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ragnarok confidential computing — attestation, measured images, KubeVirt TEE VMs.
//!
//! Ships in the `ragnarok` binary per Zyvor bundle policy (type A). Aether control plane
//! can call the same HTTP APIs when orchestrating workloads.

pub mod aether_client;
pub mod apply_profile;
pub mod attestation;
pub mod cluster_tee;
pub mod envelope;
pub mod fabric_probes;
pub mod firmware_inventory;
pub mod governance;
pub mod guestkit;
pub mod hub_bundle;
pub mod image;
pub mod isolation;
pub mod kata_catalog;
pub mod kata_hotplug;
pub mod kata_init_data;
pub mod kata_inventory;
pub mod kata_workload;
pub mod kbs;
pub mod kubevirt;
pub mod migration_gate;
pub mod models;
pub mod network;
pub mod platform_summary;
pub mod policy;
pub mod preflight;
pub mod quote_verify;
pub mod runtime_pool;
pub mod scheduler_admission;
pub mod secrets;
pub mod security_profile;
pub mod side_channel;
pub mod sovereign;
pub mod spire;
pub mod tee;
pub mod trust;
pub mod trust_enforcement;
pub mod trust_evaluate;
pub mod vault;

pub use attestation::{AttestationService, AttestationVerdict, ExplainReport};
pub use image::{ImageCatalog, ImageManifest};
pub use models::ConfidentialVmSpec;
pub use tee::{probe_host_tee, TeeCapabilities};

pub fn data_dir() -> std::path::PathBuf {
    std::env::var("RAGNAROK_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/var/lib/ragnarok"))
}
