// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Permission required to see a nav item (null = any authenticated user). */
export function navItemAllowed(
  href: string,
  can: (permission: string) => boolean,
): boolean {
  if (href === "/users" || href === "/roles") return can("user_manage");
  if (href.startsWith("/platform/clusters")) return can("cluster_manage");
  if (href === "/platform/gitops") return can("gitops_read");
  if (href === "/platform/backups") return can("backup_read");
  if (href === "/platform/templates") return can("vm_read");
  if (href === "/disaster-recovery") return can("backup_read");
  if (href === "/api-playground") return can("vm_read");
  if (href === "/plugins") return can("vm_read");
  if (href === "/ai" || href === "/intelligence") return can("ai_run");
  if (href === "/confidential") return can("vm_read");
  if (href === "/security") return can("audit_read");
  if (href === "/incidents") return can("audit_read");
  if (href === "/activity") return can("audit_read");
  return true;
}

/** Route-level permission for PermissionRoute (first match wins). */
export function routePermission(pathname: string): string | null {
  if (pathname === "/users" || pathname === "/roles") return "user_manage";
  if (pathname.startsWith("/platform/clusters")) return "cluster_manage";
  if (pathname.startsWith("/platform/templates")) return "vm_read";
  if (pathname.startsWith("/platform/quotas")) return "quota_manage";
  if (pathname.startsWith("/platform/gitops")) return "gitops_read";
  if (pathname.startsWith("/platform/backups") || pathname.startsWith("/platform/snapshots")) {
    return "backup_read";
  }
  if (pathname === "/vms/create") return "vm_write";
  if (pathname === "/api-playground") return "vm_read";
  if (pathname === "/plugins") return "vm_read";
  if (pathname === "/ai" || pathname === "/intelligence") return "ai_run";
  if (pathname === "/confidential") return "vm_read";
  if (pathname === "/security" || pathname === "/incidents" || pathname === "/activity") {
    return "audit_read";
  }
  if (pathname === "/platform/gitops") return "gitops_read";
  if (pathname === "/platform/backups" || pathname === "/disaster-recovery") {
    return "backup_read";
  }
  return null;
}
