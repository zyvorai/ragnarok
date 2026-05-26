// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use kube::Client;

use crate::error::Result;
use crate::services::cluster_manager::ClusterManager;

/// Resolves a Kubernetes client for the default or selected cluster.
#[derive(Clone)]
pub struct ClusterKube {
    clusters: Arc<ClusterManager>,
}

impl ClusterKube {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self { clusters }
    }

    pub async fn client(&self, cluster_id: Option<&str>) -> Result<Client> {
        self.clusters.get_client(cluster_id).await
    }
}
