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
    "/vms": t("nav.vms"),
    "/vms/create": t("vm.create"),
    "/ai": t("nav.ai"),
    "/intelligence": t("nav.ai"),
    "/metrics": t("nav.metrics"),
    "/observability": t("nav.observability"),
    "/settings": t("nav.settings"),
    "/storage": t("nav.storage"),
    "/networks": t("nav.networks"),
    "/security": t("nav.security"),
    "/incidents": t("nav.incidents"),
    "/platform/clusters": t("nav.clusters"),
    "/users": t("nav.users"),
  };
  return map[pathname] ?? pathname;
}
