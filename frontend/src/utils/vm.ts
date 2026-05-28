// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { VmStatus } from "@/types";

// VirtCraft-compatible VM status symbols (●, ◐, ○, ✗, ⟳, ⏸)

/** Status symbol matching VirtCraft TUI */
export function getStatusSymbol(status: VmStatus): string {
  switch (status) {
    case "running":
      return "●";
    case "starting":
      return "◐";
    case "stopped":
      return "○";
    case "failed":
      return "✗";
    case "paused":
      return "⏸";
    case "stopping":
      return "⟳";
    case "unknown":
      return "?";
    default:
      return "?";
  }
}

/** Pill badge classes (Machina-style). */
export function getStatusBadgeClasses(status: VmStatus): string {
  switch (status) {
    case "running":
      return "bg-green-500/20 text-green-400";
    case "starting":
      return "bg-orange-500/20 text-orange-400";
    case "stopped":
      return "bg-slate-500/20 text-slate-400";
    case "failed":
      return "bg-red-500/20 text-red-400";
    case "paused":
      return "bg-yellow-500/20 text-yellow-400";
    case "stopping":
      return "bg-orange-500/20 text-orange-400";
    case "unknown":
      return "bg-slate-500/20 text-slate-400";
    default:
      return "bg-slate-500/20 text-slate-400";
  }
}

/** Map VM status to a Tailwind text color class for the status symbol. */
export function getStatusColor(status: VmStatus): string {
  const badge = getStatusBadgeClasses(status);
  const text = badge.split(" ").find((c) => c.startsWith("text-"));
  return text ?? "text-slate-400";
}

/** Map VM status to a Tailwind background color class for the status dot. */
export function getStatusDotColor(status: VmStatus): string {
  switch (status) {
    case "running":
      return "bg-green-500";
    case "stopped":
      return "bg-slate-500";
    case "starting":
      return "bg-orange-500";
    case "paused":
      return "bg-yellow-500";
    case "failed":
      return "bg-red-500";
    case "stopping":
      return "bg-orange-500";
    case "unknown":
      return "bg-slate-500";
    default:
      return "bg-slate-500";
  }
}

/** Get resource usage color based on percentage thresholds */
export function getUsageColor(percentage: number): string {
  if (percentage < 70) return "text-green-400";
  if (percentage < 90) return "text-yellow-400";
  return "text-red-400";
}

export function getUsageBgColor(percentage: number): string {
  if (percentage < 70) return "bg-green-500";
  if (percentage < 90) return "bg-yellow-500";
  return "bg-red-500";
}
