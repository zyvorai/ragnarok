// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Request, State},
    http::Method,
    middleware::Next,
    response::Response,
};

use crate::middleware::request_id::RequestId;
use crate::services::audit_service::AuditEntry;
use crate::services::auth_service::Claims;
use crate::AppState;

/// Audit middleware that logs all mutation requests (POST, PUT, DELETE, PATCH).
/// Must be applied after `require_auth` so Claims are available in extensions.
pub async fn audit_log(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();

    // Only audit mutations
    if matches!(method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return next.run(req).await;
    }

    let path = req.uri().path().to_string();
    let claims = req.extensions().get::<Claims>().cloned();
    let request_id = req.extensions().get::<RequestId>().map(|r| r.0.clone());

    let response = next.run(req).await;

    // Log after response to capture status code
    if let Some(claims) = claims {
        let (action, resource_type, resource_id) = parse_action_from_path(&method, &path);
        let entry = AuditEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now(),
            username: claims.username,
            role: claims.role,
            action,
            resource_type,
            resource_id,
            method: method.to_string(),
            path,
            status_code: response.status().as_u16(),
            request_id,
        };
        state.audit_service.log(entry).await;
    }

    response
}

/// Parse action, resource type, and resource ID from the request URL path.
fn parse_action_from_path(method: &Method, path: &str) -> (String, String, String) {
    let segments: Vec<&str> = path
        .trim_start_matches("/api/v1/")
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();

    match (method, segments.as_slice()) {
        // VMs
        (&Method::POST, ["vms"]) => ("create_vm".into(), "vm".into(), String::new()),
        (&Method::DELETE, ["vms", id]) => ("delete_vm".into(), "vm".into(), id.to_string()),
        (&Method::POST, ["vms", "bulk"]) => ("bulk_action".into(), "vm".into(), "bulk".into()),
        (&Method::POST, ["vms", id, action]) => {
            (format!("{}_vm", action), "vm".into(), id.to_string())
        }
        // Storage
        (&Method::POST, ["storage", "volumes"]) => {
            ("create_volume".into(), "volume".into(), String::new())
        }
        // Plugins
        (&Method::POST, ["plugins"]) => {
            ("register_plugin".into(), "plugin".into(), String::new())
        }
        (&Method::DELETE, ["plugins", id]) => {
            ("unregister_plugin".into(), "plugin".into(), id.to_string())
        }
        (&Method::POST, ["plugins", id, "toggle"]) => {
            ("toggle_plugin".into(), "plugin".into(), id.to_string())
        }
        // Migrations
        (&Method::DELETE, ["migrations", name]) => {
            ("cancel_migration".into(), "migration".into(), name.to_string())
        }
        // Auth
        (&Method::POST, ["auth", action]) => {
            (action.to_string(), "auth".into(), String::new())
        }
        // Fallback
        _ => {
            let action = format!(
                "{}_{}",
                method.as_str().to_lowercase(),
                segments.join("_")
            );
            let rtype = segments.first().unwrap_or(&"unknown").to_string();
            let rid = segments.get(1).unwrap_or(&"").to_string();
            (action, rtype, rid)
        }
    }
}
