// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { PriorityItem } from "@/components/shell/PriorityPanel";
import type { CapacityForecast, ClusterMetrics, IncidentReport, VirtualMachine } from "@/types";

/** 0-100 fleet health score, penalized for failed VMs, open incidents, resource
 * pressure, and low capacity runway — floored at 0, capped at 100. */
export function computeHealthScore(
  failedCount: number,
  openIncidents: IncidentReport["active_incidents"],
  metrics: ClusterMetrics | null,
  capacity: CapacityForecast | null,
): number {
  let score = 100;
  score -= failedCount * 12;
  score -= openIncidents.filter((i) => i.severity === "critical").length * 15;
  score -= openIncidents.filter((i) => i.severity === "warning").length * 5;
  if ((metrics?.cpu_usage_percent ?? 0) > 90) score -= 10;
  if ((metrics?.memory_usage_percent ?? 0) > 90) score -= 10;
  if (capacity?.cpu_exhaustion_days != null && capacity.cpu_exhaustion_days < 7) score -= 8;
  if (capacity?.memory_exhaustion_days != null && capacity.memory_exhaustion_days < 7) score -= 8;
  return Math.max(0, Math.min(100, score));
}

/** One-line summary of what's driving the health score, or an all-clear message. */
export function computeHealthSummary(
  failedCount: number,
  openIncidentCount: number,
  runningCount: number,
): string {
  const parts: string[] = [];
  if (failedCount > 0) parts.push(`${failedCount} failed VM${failedCount === 1 ? "" : "s"}`);
  if (openIncidentCount > 0) {
    parts.push(`${openIncidentCount} open incident${openIncidentCount === 1 ? "" : "s"}`);
  }
  if (runningCount > 0) parts.push(`${runningCount} running`);
  if (parts.length === 0) return "Fleet is healthy — no urgent issues detected.";
  return parts.join(" · ");
}

/** Up to 5 items surfaced in the dashboard's priority panel: failed VMs, open
 * incidents, then low capacity runway — in that priority order. */
export function computePriorityItems(
  vms: VirtualMachine[],
  openIncidents: IncidentReport["active_incidents"],
  capacity: CapacityForecast | null,
): PriorityItem[] {
  const items: PriorityItem[] = [];

  vms
    .filter((v) => v.status === "failed")
    .slice(0, 3)
    .forEach((v) => {
      items.push({
        id: `vm-failed-${v.id}`,
        title: `Failed VM: ${v.name}`,
        detail: `${v.namespace} — investigate and restart or recreate`,
        state: "hot",
        href: `/vms/${encodeURIComponent(v.namespace)}/${encodeURIComponent(v.id)}`,
        icon: "vm",
      });
    });

  openIncidents.slice(0, 3).forEach((inc) => {
    items.push({
      id: `inc-${inc.id}`,
      title: inc.title,
      detail: `${inc.severity} · ${inc.incident_type.replace(/_/g, " ")}`,
      state: inc.severity === "critical" ? "hot" : "warn",
      href: "/incidents",
      icon: "incident",
    });
  });

  if (capacity?.cpu_exhaustion_days != null && capacity.cpu_exhaustion_days < 14) {
    items.push({
      id: "cap-cpu",
      title: "CPU capacity runway low",
      detail: `${capacity.cpu_exhaustion_days} days until exhaustion at current rate`,
      state: capacity.cpu_exhaustion_days < 7 ? "hot" : "warn",
      href: "/metrics",
      icon: "capacity",
    });
  }

  if (capacity?.memory_exhaustion_days != null && capacity.memory_exhaustion_days < 14) {
    items.push({
      id: "cap-mem",
      title: "Memory capacity runway low",
      detail: `${capacity.memory_exhaustion_days} days until exhaustion at current rate`,
      state: capacity.memory_exhaustion_days < 7 ? "hot" : "warn",
      href: "/metrics",
      icon: "capacity",
    });
  }

  return items.slice(0, 5);
}
