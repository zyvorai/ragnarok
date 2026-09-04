// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod ai;
pub mod audit;
pub mod auth;
pub mod backups;
pub mod cluster_ctx;
pub mod ecosystem;
pub mod intelligence;

use crate::middleware::cluster::ClusterContext;

pub fn cluster_opt(ctx: &ClusterContext) -> Option<&str> {
    ctx.0.as_deref()
}
pub mod bulk;
pub mod clusters;
pub mod confidential;
pub mod console;
pub mod custom_roles;
pub mod dashboards;
pub mod events;
pub mod fluxvm;
pub mod gitops;
pub mod governance;
pub mod guestkit_agent;
pub mod hardware;
pub mod hotplug;
pub mod import;
pub mod ipam;
pub mod license;
pub mod metrics;
pub mod mfa;
pub mod migrations;
pub mod namespaces;
pub mod network_observability;
pub mod network_policies;
pub mod networks;
pub mod security_groups;
pub mod notifications;
pub mod observability;
pub mod oidc;
pub mod plugins;
pub mod quotas;
pub mod rbac;
pub mod sessions;
pub mod settings;
pub mod snapshot_schedules;
pub mod ssh_keys;
pub mod storage;
pub mod templates;
pub mod users;
pub mod vms;

use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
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

/// Parse VM id components and validate K8s naming (no namespace ACL).
pub fn parse_vm_id_parts(id: &str, default_namespace: &str) -> Result<(String, String)> {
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

    Ok((ns, name))
}

/// Legacy helper: default-namespace-only restriction (no JWT context).
pub fn parse_vm_id(id: &str, default_namespace: &str) -> Result<(String, String)> {
    parse_vm_id_with_ns_check(id, default_namespace, &[], "viewer")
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

/// Namespace scope for list / cluster scans (admin = all namespaces).
pub fn namespace_scope_for_claims(
    claims: &Claims,
    default_namespace: &str,
) -> crate::namespace_scope::NamespaceScope {
    use crate::namespace_scope::NamespaceScope;

    if claims.role.eq_ignore_ascii_case("admin") {
        return NamespaceScope::ClusterWide;
    }
    if !claims.allowed_namespaces.is_empty() {
        return NamespaceScope::Namespaces(claims.allowed_namespaces.clone());
    }
    NamespaceScope::Namespaces(vec![default_namespace.to_string()])
}

/// Resolve list scope from JWT claims and an optional `?namespace=` filter.
pub fn namespace_scope_from_query(
    claims: &Claims,
    default_namespace: &str,
    query_namespace: Option<&str>,
) -> Result<crate::namespace_scope::NamespaceScope> {
    if let Some(ns) = query_namespace {
        enforce_namespace_access(
            ns,
            default_namespace,
            &claims.role,
            &claims.allowed_namespaces,
        )?;
        return Ok(crate::namespace_scope::NamespaceScope::Namespaces(vec![
            ns.to_string()
        ]));
    }
    Ok(namespace_scope_for_claims(claims, default_namespace))
}

/// Back-compat alias.
pub fn vm_list_scope_for_claims(
    claims: &Claims,
    default_namespace: &str,
) -> crate::namespace_scope::NamespaceScope {
    namespace_scope_for_claims(claims, default_namespace)
}

/// Explicit namespace names for callers that cannot use cluster-wide list (e.g. filters).
/// Returns an empty vec for admin — pair with `namespace_scope_for_claims` or `is_admin` checks.
pub fn namespaces_for_claims(claims: &Claims, default_namespace: &str) -> Vec<String> {
    match namespace_scope_for_claims(claims, default_namespace) {
        crate::namespace_scope::NamespaceScope::ClusterWide => Vec::new(),
        crate::namespace_scope::NamespaceScope::Namespaces(ns) => ns,
    }
}

/// Parse a VM ID with JWT namespace grants (Track 1 R2b).
pub fn parse_vm_id_for_claims(
    id: &str,
    default_namespace: &str,
    claims: &Claims,
) -> Result<(String, String)> {
    let (ns, name) = parse_vm_id_parts(id, default_namespace)?;
    enforce_namespace_access(
        &ns,
        default_namespace,
        &claims.role,
        &claims.allowed_namespaces,
    )?;
    Ok((ns, name))
}

/// Parse a VM ID with explicit namespace access check (tests / internal).
pub fn parse_vm_id_with_ns_check(
    id: &str,
    default_namespace: &str,
    allowed_namespaces: &[String],
    role: &str,
) -> Result<(String, String)> {
    let (ns, name) = parse_vm_id_parts(id, default_namespace)?;
    enforce_namespace_access(ns.as_str(), default_namespace, role, allowed_namespaces)?;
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
        regex::Regex::new(r"^\d+(\.\d+)?(Ki|Mi|Gi|Ti)$").expect("Memory format regex is valid")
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
    /// VM list only today (routes/vms.rs::list_vms) -- harmless no-op query
    /// param on endpoints that don't read it. A separate #[serde(flatten)]
    /// wrapper struct was tried first but axum's Query extractor (built on
    /// serde_urlencoded) doesn't support flatten reliably -- it 400s
    /// whenever the flattened fields aren't all present, so this lives
    /// directly on the shared struct instead.
    pub search: Option<String>,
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
