// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useAuthStore } from "@/stores/auth";
import { hasPermission } from "@/utils/roles";

/** Fine-grained permission checks (Track 1 R2). */
export function usePermissions() {
  const role = useAuthStore((s) => s.user?.role);
  const granted = useAuthStore((s) => s.permissions);

  const can = (permission: string) => hasPermission(role, permission, granted);

  return {
    can,
    canReadVms: can("vm_read"),
    canWriteVm: can("vm_write"),
    canDeleteVm: can("vm_delete"),
    canMigrateVm: can("vm_migrate"),
    canManageUsers: can("user_manage"),
    canManageCluster: can("cluster_manage"),
    canManageSettings: can("settings_admin"),
    canManageQuotas: can("quota_manage"),
    canRunAi: can("ai_run"),
    canAuditRead: can("audit_read"),
    canGitopsRead: can("gitops_read"),
    canGitopsWrite: can("gitops_write"),
    canBackupRead: can("backup_read"),
    canManagePlugins: can("plugin_manage"),
  };
}
