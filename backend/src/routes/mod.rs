pub mod ai;
pub mod auth;
pub mod console;
pub mod metrics;
pub mod networks;
pub mod storage;
pub mod vms;

use crate::error::{AppError, Result};
use std::sync::OnceLock;

static K8S_NAME_RE: OnceLock<regex::Regex> = OnceLock::new();

fn k8s_name_regex() -> &'static regex::Regex {
    K8S_NAME_RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9]([a-z0-9\-]{0,61}[a-z0-9])?$")
            .expect("K8s name regex is valid")
    })
}

/// Parse a VM ID in "namespace/name" or "name" format with validation.
pub fn parse_vm_id(id: &str, default_namespace: &str) -> Result<(String, String)> {
    tracing::debug!("Parsing VM ID: '{}'", id);
    let (ns, name) = if let Some((ns, name)) = id.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        (default_namespace.to_string(), id.to_string())
    };

    if !k8s_name_regex().is_match(&ns) {
        tracing::warn!("Invalid namespace in VM ID '{}': namespace='{}'", id, ns);
        return Err(AppError::ValidationError(format!(
            "Invalid namespace '{}': must be lowercase alphanumeric with hyphens, 1-63 chars",
            ns
        )));
    }
    if !k8s_name_regex().is_match(&name) {
        tracing::warn!("Invalid name in VM ID '{}': name='{}'", id, name);
        return Err(AppError::ValidationError(format!(
            "Invalid name '{}': must be lowercase alphanumeric with hyphens, 1-63 chars",
            name
        )));
    }

    tracing::debug!("Parsed VM ID: namespace='{}' name='{}'", ns, name);
    Ok((ns, name))
}

/// Validate a Kubernetes resource name.
pub fn validate_k8s_name(name: &str, field: &str) -> Result<()> {
    if name.is_empty() {
        tracing::warn!("K8s name validation failed: {} is empty", field);
        return Err(AppError::ValidationError(format!(
            "{} cannot be empty",
            field
        )));
    }
    if !k8s_name_regex().is_match(name) {
        tracing::warn!("K8s name validation failed: {}='{}' does not match pattern", field, name);
        return Err(AppError::ValidationError(format!(
            "{} '{}' must be lowercase alphanumeric with hyphens, 1-63 chars",
            field, name
        )));
    }
    Ok(())
}
