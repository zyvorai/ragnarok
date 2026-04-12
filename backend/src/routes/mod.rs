pub mod ai;
pub mod auth;
pub mod bulk;
pub mod console;
pub mod metrics;
pub mod migrations;
pub mod networks;
pub mod plugins;
pub mod storage;
pub mod vms;

use crate::error::{AppError, Result};
use std::sync::OnceLock;

static K8S_NAME_RE: OnceLock<regex::Regex> = OnceLock::new();
static MEMORY_FORMAT_RE: OnceLock<regex::Regex> = OnceLock::new();

fn k8s_name_regex() -> &'static regex::Regex {
    K8S_NAME_RE.get_or_init(|| {
        regex::Regex::new(r"^[a-z0-9]([a-z0-9\-]{0,61}[a-z0-9])?$")
            .expect("K8s name regex is valid")
    })
}

/// Parse a VM ID in "namespace/name" or "name" format with validation.
/// Enforces that the resolved namespace matches the configured default namespace
/// to prevent cross-namespace access.
pub fn parse_vm_id(id: &str, default_namespace: &str) -> Result<(String, String)> {
    let (ns, name) = if let Some((ns, name)) = id.split_once('/') {
        (ns.to_string(), name.to_string())
    } else {
        (default_namespace.to_string(), id.to_string())
    };

    if !k8s_name_regex().is_match(&ns) {
        return Err(AppError::ValidationError(format!(
            "Invalid namespace '{}': must be lowercase alphanumeric with hyphens, 1-63 chars",
            ns
        )));
    }
    if !k8s_name_regex().is_match(&name) {
        return Err(AppError::ValidationError(format!(
            "Invalid name '{}': must be lowercase alphanumeric with hyphens, 1-63 chars",
            name
        )));
    }

    // Enforce namespace scope — prevent cross-namespace access
    if ns != default_namespace {
        return Err(AppError::Forbidden(format!(
            "Access denied: operations are restricted to namespace '{}'",
            default_namespace
        )));
    }

    Ok((ns, name))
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

/// Validate a memory format string (e.g., "4Gi", "512Mi").
pub fn validate_memory_format(memory: &str) -> Result<()> {
    let re = MEMORY_FORMAT_RE.get_or_init(|| {
        regex::Regex::new(r"^\d+(\.\d+)?(Ki|Mi|Gi|Ti)$")
            .expect("Memory format regex is valid")
    });
    if !re.is_match(memory) {
        return Err(AppError::ValidationError(
            "Memory must be in format like '4Gi', '512Mi', etc.".to_string(),
        ));
    }
    Ok(())
}

/// Validate that a string is safe to use in K8s label/field selectors.
/// Prevents selector injection by rejecting special characters.
pub fn validate_selector_value(value: &str, field: &str) -> Result<()> {
    if value.is_empty() {
        return Err(AppError::ValidationError(format!(
            "{} cannot be empty",
            field
        )));
    }
    if value.len() > 63 {
        return Err(AppError::ValidationError(format!(
            "{} must be 63 characters or fewer",
            field
        )));
    }
    // K8s label values: [a-z0-9A-Z]([a-z0-9A-Z._-]*[a-z0-9A-Z])?
    // We use the stricter k8s name regex (lowercase only) which is safe for selectors
    if !k8s_name_regex().is_match(value) {
        return Err(AppError::ValidationError(format!(
            "{} '{}' contains invalid characters for K8s selectors",
            field, value
        )));
    }
    Ok(())
}
