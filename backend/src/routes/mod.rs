pub mod ai;
pub mod audit;
pub mod auth;
pub mod backups;
pub mod cluster_ctx;

use crate::middleware::cluster::ClusterContext;

pub fn cluster_opt(ctx: &ClusterContext) -> Option<&str> {
    ctx.0.as_deref()
}
pub mod oidc;
pub mod snapshot_schedules;
pub mod bulk;
pub mod clusters;
pub mod gitops;
pub mod console;
pub mod events;
pub mod hardware;
pub mod hotplug;
pub mod import;
pub mod ipam;
pub mod metrics;
pub mod migrations;
pub mod network_policies;
pub mod networks;
pub mod observability;
pub mod network_observability;
pub mod notifications;
pub mod plugins;
pub mod quotas;
pub mod rbac;
pub mod settings;
pub mod ssh_keys;
pub mod storage;
pub mod templates;
pub mod users;
pub mod vms;

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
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
/// Enforces namespace access based on user's `allowed_namespaces`.
/// If `allowed_namespaces` is empty, falls back to `default_namespace` restriction.
pub fn parse_vm_id(id: &str, default_namespace: &str) -> Result<(String, String)> {
    parse_vm_id_with_ns_check(id, default_namespace, &[])
}

/// Parse a VM ID with explicit namespace access check.
/// `allowed_namespaces` empty = restricted to `default_namespace` only.
/// `allowed_namespaces` non-empty = restricted to those namespaces.
pub fn parse_vm_id_with_ns_check(
    id: &str,
    default_namespace: &str,
    allowed_namespaces: &[String],
) -> Result<(String, String)> {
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

    // Enforce namespace scope
    if !allowed_namespaces.is_empty() {
        // User has explicit namespace restrictions
        if !allowed_namespaces.iter().any(|n| n == &ns) {
            return Err(AppError::Forbidden(format!(
                "Access denied: you do not have access to namespace '{}'",
                ns
            )));
        }
    } else {
        // No per-user restrictions — fall back to global default namespace
        if ns != default_namespace {
            return Err(AppError::Forbidden(format!(
                "Access denied: operations are restricted to namespace '{}'",
                default_namespace
            )));
        }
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

// ── Pagination ──

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

impl PaginationParams {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }

    pub fn per_page(&self) -> u32 {
        self.per_page.unwrap_or(50).clamp(1, 200)
    }

    pub fn offset(&self) -> usize {
        ((self.page() - 1) * self.per_page()) as usize
    }

    pub fn limit(&self) -> usize {
        self.per_page() as usize
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: usize,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn from_vec(all_items: Vec<T>, params: &PaginationParams) -> Self {
        let total = all_items.len();
        let per_page = params.per_page();
        let total_pages = if total == 0 {
            1
        } else {
            ((total as f64) / (per_page as f64)).ceil() as u32
        };
        let items: Vec<T> = all_items
            .into_iter()
            .skip(params.offset())
            .take(params.limit())
            .collect();
        Self {
            items,
            total,
            page: params.page(),
            per_page,
            total_pages,
        }
    }
}
