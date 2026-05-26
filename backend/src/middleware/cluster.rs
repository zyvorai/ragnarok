// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};

/// Selected cluster from `X-Cluster-Id` header (optional).
#[derive(Clone, Debug, Default)]
pub struct ClusterContext(pub Option<String>);

pub async fn inject_cluster_context(mut req: Request, next: Next) -> Response {
    let cluster_id = req
        .headers()
        .get("X-Cluster-Id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    req.extensions_mut().insert(ClusterContext(cluster_id));
    next.run(req).await
}
