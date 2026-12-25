// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod client;

pub use client::*;

use crate::error::{AppError, Result};
use std::sync::Arc;
use tokio::sync::OnceCell;

/// Lazily created client for the one cluster this server manages.
#[derive(Clone, Default)]
pub struct KubeHandle(Arc<OnceCell<::kube::Client>>);

impl KubeHandle {
    pub async fn client(&self) -> Result<::kube::Client> {
        self.0
            .get_or_try_init(create_client)
            .await
            .cloned()
            .map_err(|e| {
                tracing::warn!("Kubernetes client unavailable: {e}");
                AppError::Unavailable("No Kubernetes cluster is configured".to_string())
            })
    }
}
