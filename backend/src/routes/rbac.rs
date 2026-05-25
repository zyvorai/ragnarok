use axum::Json;
use serde::Serialize;
use serde_json::{json, Value};

use crate::middleware::permissions::{has_permission, Permission};

#[derive(Serialize)]
struct MatrixRow {
    permission: &'static str,
    description: &'static str,
    admin: bool,
    developer: bool,
    viewer: bool,
}

fn permission_meta(p: Permission) -> (&'static str, &'static str) {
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

    Json(json!({
        "roles": ["admin", "developer", "viewer"],
        "matrix": matrix,
    }))
}
