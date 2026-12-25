// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Permission a route needs (null = any signed-in user). */
export function routePermission(pathname: string): string | null {
  if (pathname === "/users" || pathname === "/roles") return "user_manage";
  if (pathname === "/activity") return "audit_read";
  if (pathname === "/" || pathname === "/workloads" || pathname === "/pools") return "kata_read";
  return null;
}
