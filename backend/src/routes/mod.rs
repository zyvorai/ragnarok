// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod audit;
pub mod auth;
pub mod custom_roles;
pub mod kata;
pub mod license;
pub mod mfa;
pub mod namespaces;
pub mod oidc;
pub mod rbac;
pub mod sessions;
pub mod settings;
pub mod users;

use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
use std::sync::OnceLock;

static K8S_NAME_RE: OnceLock<regex::Regex> = OnceLock::new();

fn k8s_name_regex() -> &'static regex::Regex {
    K8S_NAME_RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9]([a-z0-9\-]{0,61}[a-z0-9])?$")
            .expect("K8s name regex is valid")
    })
}

/// Enforce namespace ACL for authenticated routes (R2b).
/// Admin: any namespace. Others: `allowed_namespaces` or default only.
pub fn enforce_namespace_access(
    ns: &str,
    default_namespace: &str,
    role: &str,
    allowed_namespaces: &[String],
) -> Result<()> {
    if role.eq_ignore_ascii_case("admin") {
        return Ok(());
    }
    if !allowed_namespaces.is_empty() {
        if !allowed_namespaces.iter().any(|n| n == ns) {
            return Err(AppError::Forbidden(format!(
                "Access denied: you do not have access to namespace '{}'",
                ns
            )));
        }
        return Ok(());
    }
    if ns != default_namespace {
        return Err(AppError::Forbidden(format!(
            "Access denied: operations are restricted to namespace '{}'",
            default_namespace
        )));
    }
    Ok(())
}

/// Namespaces a caller may see. `None` means all of them (admins).
pub fn allowed_namespaces(claims: &Claims, default_namespace: &str) -> Option<Vec<String>> {
    if claims.role.eq_ignore_ascii_case("admin") {
        None
    } else if claims.allowed_namespaces.is_empty() {
        Some(vec![default_namespace.to_string()])
    } else {
        Some(claims.allowed_namespaces.clone())
    }
}

/// Validate a Kubernetes resource name.
pub fn validate_k8s_name(name: &str, field: &str) -> Result<()> {
    if name.is_empty() {
        return Err(AppError::ValidationError(format!(
            "{} cannot be empty",
            field
        )));
    }
    if !k8s_name_regex().is_match(name) {
        return Err(AppError::ValidationError(format!(
            "{} '{}' must be lowercase alphanumeric with hyphens, 1-63 chars",
            field, name
        )));
    }
    Ok(())
}
