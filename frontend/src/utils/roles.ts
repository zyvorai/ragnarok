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
