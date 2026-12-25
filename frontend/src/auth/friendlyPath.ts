// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { safeRedirectPath } from "./safeRedirectPath";

/** Map app paths to human-readable labels for login banners. */
export function friendlyPathFrom(raw: string, t: (key: string) => string): string {
  const safe = safeRedirectPath(raw, "");
  if (!safe) return "";
  const pathname = safe.split("?")[0]?.split("#")[0] ?? safe;
  const map: Record<string, string> = {
    "/": t("nav.dashboard"),
    "/workloads": t("nav.workloads"),
    "/pools": t("nav.pools"),
    "/activity": t("nav.activity"),
    "/settings": t("nav.settings"),
    "/users": t("nav.users"),
    "/roles": t("nav.roles"),
  };
  return map[pathname] ?? pathname;
}
