// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Breadcrumb labels keyed by cumulative path. */
export const routeLabels: Record<string, string> = {
  "/": "Dashboard",
  "/vms": "Virtual Machines",
  "/vms/create": "Create VM",
  "/ipam": "IPAM",
  "/networks": "Networks",
  "/network-policies": "Network Policies",
  "/security-groups": "Security Groups",
  "/disaster-recovery": "Disaster Recovery",
  "/storage": "Storage",
  "/metrics": "Metrics",
  "/observability": "Observability",
  "/intelligence": "Intelligence",
  "/confidential": "Confidential Hub",
  "/platform": "Platform",
  "/security": "Security",
  "/incidents": "Incidents",
  "/plugins": "Plugins",
  "/activity": "Activity",
  "/api-playground": "API Playground",
  "/settings": "Settings",
  "/users": "Users",
  "/roles": "Roles",
};

const platformSectionLabels: Record<string, string> = {
  templates: "Templates",
  clusters: "Clusters",
  policies: "Network Policies",
  mesh: "Service Mesh",
  backups: "Backups",
  snapshots: "Snapshot Schedules",
  quotas: "Quotas",
  gitops: "GitOps",
  grafana: "Grafana",
};

/** Resolve a breadcrumb label for a path segment (handles dynamic routes). */
export function resolveRouteLabel(
  cumulativePath: string,
  segments: string[],
  segmentIndex: number,
): string {
  const exact = routeLabels[cumulativePath];
  if (exact) return exact;

  const seg = segments[segmentIndex];

  if (segments[0] === "platform" && segmentIndex === 1) {
    return platformSectionLabels[seg] ?? seg.charAt(0).toUpperCase() + seg.slice(1);
  }

  if (segments[0] === "vms" && segmentIndex === 1) {
    if (seg === "create") return "Create VM";
    return "VM Details";
  }

  if (segments[0] === "platform" && segmentIndex === 0) {
    return "Platform";
  }

  return decodeURIComponent(seg).replace(/-/g, " ");
}

/** Navbar page title for the current pathname. */
export function resolvePageTitle(pathname: string): string {
  if (pathname === "/") return "Dashboard";
  const segments = pathname.split("/").filter(Boolean);
  if (segments.length === 0) return "Dashboard";
  let cumulative = "";
  let lastLabel = "Ragnarok";
  for (let i = 0; i < segments.length; i++) {
    cumulative += `/${segments[i]}`;
    lastLabel = resolveRouteLabel(cumulative, segments, i);
  }
  return lastLabel;
}
