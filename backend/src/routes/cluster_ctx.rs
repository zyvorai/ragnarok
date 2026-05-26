// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::http::HeaderMap;

use crate::middleware::cluster::ClusterContext;

pub fn cluster_id_from_extensions(ctx: &ClusterContext) -> Option<&str> {
    ctx.0.as_deref()
}

pub fn cluster_id_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get("X-Cluster-Id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
