// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Fine-grained permission matrix by role (Admin / Developer / Viewer).

use serde::Serialize;

use crate::error::AppError;
use crate::services::auth_service::Claims;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    KataRead,
    KataWrite,
    PoolManage,
    UserManage,
    SettingsAdmin,
    AuditRead,
}

impl Permission {
    pub const ALL: &'static [Permission] = &[
        Permission::KataRead,
        Permission::KataWrite,
        Permission::PoolManage,
        Permission::UserManage,
        Permission::SettingsAdmin,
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
        "developer" => matches!(
            perm,
            Permission::KataRead | Permission::KataWrite | Permission::AuditRead
        ),
        "viewer" => matches!(perm, Permission::KataRead | Permission::AuditRead),
        _ => false,
    }
}

pub fn permission_meta(p: Permission) -> (&'static str, &'static str) {
    match p {
        Permission::KataRead => ("kata_read", "View RuntimeClasses, pools and Kata pods"),
        Permission::KataWrite => ("kata_write", "Create and delete Kata pods"),
        Permission::PoolManage => ("pool_manage", "Create and delete runtime pools"),
        Permission::UserManage => ("user_manage", "Manage users and roles"),
        Permission::SettingsAdmin => ("settings_admin", "Change system settings"),
        Permission::AuditRead => ("audit_read", "View audit logs"),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles() {
        for p in Permission::ALL {
            assert!(has_permission("Admin", *p));
        }
        assert!(has_permission("developer", Permission::KataWrite));
        assert!(!has_permission("developer", Permission::PoolManage));
        assert!(has_permission("viewer", Permission::KataRead));
        assert!(!has_permission("viewer", Permission::KataWrite));
    }

    #[test]
    fn extras_grant_and_unknown_ids_are_dropped() {
        let extra = vec!["pool_manage".to_string()];
        assert!(has_permission_with_extras(
            "developer",
            Permission::PoolManage,
            &extra
        ));
        assert_eq!(
            sanitize_extra_permissions_csv("pool_manage,vm_delete,audit_read"),
            "pool_manage,audit_read"
        );
    }
}
