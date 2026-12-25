// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Normalize API role strings (stored lowercase in DB). */
export function normalizeRole(role: string | undefined): string {
  return (role ?? "").toLowerCase();
}

export function isAdminRole(role: string | undefined): boolean {
  return normalizeRole(role) === "admin";
}

export function isDeveloperRole(role: string | undefined): boolean {
  return normalizeRole(role) === "developer";
}

export function canWriteRole(role: string | undefined): boolean {
  const r = normalizeRole(role);
  return r === "admin" || r === "developer";
}

/** Check permission from API list (`GET /auth/permissions`) or role fallback. */
export function hasPermission(
  role: string | undefined,
  permission: string,
  granted?: string[] | null,
): boolean {
  if (granted?.includes(permission)) return true;
  const r = normalizeRole(role);
  if (r === "admin") return true;
  if (r === "developer") {
    return ["kata_read", "kata_write", "audit_read"].includes(permission);
  }
  if (r === "viewer") {
    return ["kata_read", "audit_read"].includes(permission);
  }
  return false;
}
