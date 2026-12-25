// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::Json;
use serde::Serialize;
use serde_json::{Value, json};

use crate::middleware::permissions::{Permission, has_permission, permission_meta};

#[derive(Serialize)]
struct MatrixRow {
    permission: &'static str,
    description: &'static str,
    admin: bool,
    developer: bool,
    viewer: bool,
}

/// Full role × permission matrix for the admin UI.
pub async fn permission_matrix() -> Json<Value> {
    let matrix: Vec<MatrixRow> = Permission::ALL
        .iter()
        .map(|p| {
            let (id, description) = permission_meta(*p);
            MatrixRow {
                permission: id,
                description,
                admin: has_permission("admin", *p),
                developer: has_permission("developer", *p),
                viewer: has_permission("viewer", *p),
            }
        })
        .collect();

    let valid_ids: Vec<&str> = Permission::ALL
        .iter()
        .map(|p| permission_meta(*p).0)
        .collect();

    Json(json!({
        "roles": ["admin", "developer", "viewer"],
        "matrix": matrix,
        "valid_extra_permissions": valid_ids,
    }))
}
