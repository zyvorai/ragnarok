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
    canWriteKata: can("kata_write"),
    canManagePools: can("pool_manage"),
    canManageUsers: can("user_manage"),
    canManageSettings: can("settings_admin"),
  };
}
