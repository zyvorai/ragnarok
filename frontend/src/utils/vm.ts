// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { VmStatus } from "@/types";

// VirtCraft-compatible VM status colors and symbols

/** Status symbol matching VirtCraft TUI (●, ◐, ○, ✗, ⟳, ⏸) */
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

/** Map VM status to a Tailwind text color class for the status symbol. */
export function getStatusColor(status: VmStatus): string {
  switch (status) {
    case "running":
      return "text-success";       // #32CD32
    case "starting":
      return "text-warning";       // #FFC800
    case "stopped":
      return "text-slate-400";     // gray
    case "paused":
      return "text-warning";       // #FFC800
    case "failed":
      return "text-danger";        // #DC322F
    case "stopping":
      return "text-warning";
    case "unknown":
      return "text-slate-500";
    default:
      return "text-slate-500";
  }
}

/** Map VM status to a Tailwind background color class for the status dot. */
export function getStatusDotColor(status: VmStatus): string {
  switch (status) {
    case "running":
      return "bg-success";
    case "stopped":
      return "bg-slate-500";
    case "starting":
      return "bg-warning";
    case "paused":
      return "bg-warning";
    case "failed":
      return "bg-danger";
    case "stopping":
      return "bg-warning";
    case "unknown":
      return "bg-slate-500";
    default:
      return "bg-slate-500";
  }
}

/** Get resource usage color based on percentage thresholds (VirtCraft style) */
export function getUsageColor(percentage: number): string {
  if (percentage < 70) return "text-success";
  if (percentage < 90) return "text-warning";
  return "text-danger";
}

export function getUsageBgColor(percentage: number): string {
  if (percentage < 70) return "bg-success";
  if (percentage < 90) return "bg-warning";
  return "bg-danger";
}
