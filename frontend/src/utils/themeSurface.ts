// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ThemeId } from "@/stores/theme";

export function navbarShellClass(theme: ThemeId): string {
  switch (theme) {
    case "steel":
      return "border-[rgba(140,160,190,0.18)] bg-gradient-to-b from-[#0f141a] via-[#1a222d] to-[#0c1117] shadow-[inset_0_1px_0_rgba(255,255,255,0.06),0_10px_30px_rgba(0,0,0,0.45)]";
    case "aurora":
      return "navbar-blur navbar-aurora border-violet-500/25";
    default:
      return "navbar-blur navbar-glass-accent relative border-slate-800/40";
  }
}

export function dropdownSurfaceClass(theme: ThemeId): string {
  if (theme === "steel") {
    return "nav-steel-dropdown nav-dropdown-surface rounded-xl shadow-2xl p-2";
  }
  if (theme === "aurora") {
    return "nav-aurora-dropdown nav-dropdown-surface rounded-xl shadow-2xl p-2";
  }
  return "nav-dropdown-surface rounded-xl shadow-2xl p-2";
}

export function dropdownItemClass(active: boolean, _theme: ThemeId): string {
  return active
    ? "text-aether bg-aether/10"
    : "text-slate-400 hover:text-slate-100 hover:bg-slate-800/80";
}

export function navGroupButtonClass(active: boolean, theme: ThemeId): string {
  const base =
    "flex items-center gap-1.5 px-3 py-2 text-sm font-medium rounded-xl transition-all cursor-pointer border-0 bg-transparent";
  if (theme === "steel") {
    return `${base} ${active ? "nav-steel-link-active text-[#eef3f8]" : "text-[#9aa8b8] hover:text-white"}`;
  }
  if (theme === "aurora") {
    return `${base} ${active ? "nav-aurora-link-active text-[#f5f3ff]" : "text-[#a89ec8] hover:text-[#f5f3ff]"}`;
  }
  return `${base} ${active ? "nav-pill-active" : "nav-pill"}`;
}

export function themeSelectClass(theme: ThemeId): string {
  const base =
    "rounded-lg border px-2 py-1 text-xs outline-none focus-visible:ring-2 focus-visible:ring-aether/40";
  switch (theme) {
    case "steel":
      return `${base} nav-steel-select text-[#d7dde5]`;
    case "aurora":
      return `${base} nav-aurora-select text-violet-100`;
    default:
      return `${base} border-slate-700/80 bg-slate-900/60 text-slate-200`;
  }
}
