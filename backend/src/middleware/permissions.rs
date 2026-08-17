// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Fine-grained permission matrix by role (Admin / Developer / Viewer).

use axum::{extract::Request, middleware::Next, response::Response};
use serde::Serialize;

use crate::error::AppError;
use crate::services::auth_service::Claims;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    VmRead,
    VmWrite,
    VmDelete,
    VmMigrate,
    StorageWrite,
    NetworkWrite,
    GitopsRead,
    GitopsWrite,
    GitopsReconcile,
    BackupRead,
    BackupWrite,
    ClusterManage,
    UserManage,
    QuotaManage,
    SettingsAdmin,
    PluginManage,
    AiRun,
    AuditRead,
}

impl Permission {
    pub const ALL: &'static [Permission] = &[
        Permission::VmRead,
        Permission::VmWrite,
        Permission::VmDelete,
        Permission::VmMigrate,
        Permission::StorageWrite,
        Permission::NetworkWrite,
        Permission::GitopsRead,
        Permission::GitopsWrite,
        Permission::GitopsReconcile,
        Permission::BackupRead,
        Permission::BackupWrite,
        Permission::ClusterManage,
        Permission::UserManage,
        Permission::QuotaManage,
        Permission::SettingsAdmin,
        Permission::PluginManage,
        Permission::AiRun,
        Permission::AuditRead,
    ];
}

pub fn permissions_for_role(role: &str) -> Vec<Permission> {
    Permission::ALL
        .iter()
        .copied()
        .filter(|p| has_permission(role, *p))
        .collect()
}

pub fn permission_id(perm: Permission) -> &'static str {
    permission_meta(perm).0
}

pub fn parse_extra_permissions(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Keep only known permission IDs; returns comma-separated storage form.
/// Merge per-user extras with a custom role permission CSV (deduplicated, sorted).
pub fn merge_permission_ids(user_extras: &[String], role_permissions_csv: &str) -> Vec<String> {
    let valid: std::collections::HashSet<&str> = Permission::ALL
        .iter()
        .map(|p| permission_meta(*p).0)
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for id in user_extras
        .iter()
        .chain(parse_extra_permissions(role_permissions_csv).iter())
    {
        if valid.contains(id.as_str()) && seen.insert(id.clone()) {
            out.push(id.clone());
        }
    }
    out.sort();
    out
}

pub fn sanitize_extra_permissions_csv(raw: &str) -> String {
    let valid: std::collections::HashSet<&str> = Permission::ALL
        .iter()
        .map(|p| permission_meta(*p).0)
        .collect();
    parse_extra_permissions(raw)
        .into_iter()
        .filter(|id| valid.contains(id.as_str()))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn has_permission(role: &str, perm: Permission) -> bool {
    has_permission_with_extras(role, perm, &[] as &[String])
}

pub fn has_permission_with_extras(role: &str, perm: Permission, extra: &[String]) -> bool {
    if has_role_permission(role, perm) {
        return true;
    }
    let id = permission_id(perm);
    extra.iter().any(|e| e == id)
}

fn has_role_permission(role: &str, perm: Permission) -> bool {
    match role.to_ascii_lowercase().as_str() {
        "admin" => true,
        "developer" => !matches!(
            perm,
            Permission::VmDelete
                | Permission::ClusterManage
                | Permission::UserManage
                | Permission::QuotaManage
                | Permission::SettingsAdmin
        ),
        "viewer" => matches!(
            perm,
            Permission::VmRead
                | Permission::GitopsRead
                | Permission::BackupRead
                | Permission::AuditRead
        ),
        _ => false,
    }
}

pub fn permission_meta(p: Permission) -> (&'static str, &'static str) {
    match p {
        Permission::VmRead => ("vm_read", "View VMs and details"),
        Permission::VmWrite => ("vm_write", "Create and update VMs"),
        Permission::VmDelete => ("vm_delete", "Delete VMs"),
        Permission::VmMigrate => ("vm_migrate", "Live-migrate VMs"),
        Permission::StorageWrite => ("storage_write", "Manage storage and snapshots"),
        Permission::NetworkWrite => ("network_write", "Manage networks"),
        Permission::GitopsRead => ("gitops_read", "View GitOps repos and sync log"),
        Permission::GitopsWrite => ("gitops_write", "Edit GitOps configuration"),
        Permission::GitopsReconcile => ("gitops_reconcile", "Trigger GitOps reconcile"),
        Permission::BackupRead => ("backup_read", "View backups and schedules"),
        Permission::BackupWrite => ("backup_write", "Create/restore backups"),
        Permission::ClusterManage => ("cluster_manage", "Register and manage clusters"),
        Permission::UserManage => ("user_manage", "Manage users and roles"),
        Permission::QuotaManage => ("quota_manage", "Manage resource quotas"),
        Permission::SettingsAdmin => ("settings_admin", "Change system settings"),
        Permission::PluginManage => ("plugin_manage", "Install and configure plugins"),
        Permission::AiRun => ("ai_run", "Run AI provisioning and automation"),
        Permission::AuditRead => ("audit_read", "View audit logs"),
    }
}

fn claims_from_request(req: &Request) -> Result<&Claims, AppError> {
    req.extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::AuthError("Missing authentication".to_string()))
}

pub fn check_permission(claims: &Claims, perm: Permission) -> Result<(), AppError> {
    if has_permission_with_extras(claims.role.as_str(), perm, &claims.extra_permissions) {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "Insufficient permissions: {} required",
            permission_id(perm)
        )))
    }
}

pub fn permissions_for_user(role: &str, extra: &[String]) -> Vec<Permission> {
    Permission::ALL
        .iter()
        .copied()
        .filter(|p| has_permission_with_extras(role, *p, extra))
        .collect()
}

/// Middleware factory: require a specific permission (after `require_auth`).
pub async fn require_permission(
    req: Request,
    next: Next,
    perm: Permission,
) -> Result<Response, AppError> {
    let claims = claims_from_request(&req)?;
    check_permission(claims, perm)?;
    Ok(next.run(req).await)
}

pub async fn require_vm_delete(req: Request, next: Next) -> Result<Response, AppError> {
    require_permission(req, next, Permission::VmDelete).await
}

pub async fn require_cluster_manage(req: Request, next: Next) -> Result<Response, AppError> {
    require_permission(req, next, Permission::ClusterManage).await
}

pub async fn require_user_manage(req: Request, next: Next) -> Result<Response, AppError> {
    require_permission(req, next, Permission::UserManage).await
}

pub async fn require_settings_admin(req: Request, next: Next) -> Result<Response, AppError> {
    require_permission(req, next, Permission::SettingsAdmin).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_has_all() {
        for p in Permission::ALL {
            assert!(has_permission("admin", *p));
            assert!(has_permission("Admin", *p));
        }
    }

    #[test]
    fn developer_cannot_delete_or_manage_cluster() {
        assert!(!has_permission("developer", Permission::VmDelete));
        assert!(!has_permission("Developer", Permission::ClusterManage));
        assert!(has_permission("developer", Permission::VmWrite));
    }

    #[test]
    fn viewer_read_only() {
        assert!(has_permission("viewer", Permission::VmRead));
        assert!(!has_permission("viewer", Permission::VmWrite));
    }

    #[test]
    fn extra_permission_grants_vm_delete_to_developer() {
        let extra = vec!["vm_delete".to_string()];
        assert!(has_permission_with_extras(
            "developer",
            Permission::VmDelete,
            &extra,
        ));
    }

    #[test]
    fn sanitize_strips_unknown_ids() {
        assert_eq!(
            sanitize_extra_permissions_csv("vm_delete,not_real,quota_manage"),
            "vm_delete,quota_manage"
        );
    }

    #[test]
    fn merge_permission_ids_dedupes() {
        let user = vec!["vm_delete".to_string()];
        let merged = merge_permission_ids(&user, "quota_manage,vm_delete");
        assert_eq!(merged, vec!["quota_manage", "vm_delete"]);
    }
}
