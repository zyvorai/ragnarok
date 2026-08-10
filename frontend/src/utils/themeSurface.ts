// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ThemeId } from "@/stores/theme";

export function navbarShellClass(theme: ThemeId): string {
  switch (theme) {
    case "steel":
      return "navbar-solid navbar-glass border-[#1F2937] bg-[#11151C]";
    case "aurora":
      return "navbar-solid navbar-glass border-violet-500/25 bg-[#11151C]";
    default:
      return "navbar-solid navbar-glass border-[#1F2937] bg-[#11151C]";
  }
}

export function dropdownSurfaceClass(theme: ThemeId): string {
  if (theme === "steel") {
    return "nav-steel-dropdown nav-dropdown-surface rounded-xl shadow-lg p-2";
  }
  if (theme === "aurora") {
    return "nav-aurora-dropdown nav-dropdown-surface rounded-xl shadow-lg p-2";
  }
  return "nav-dropdown-surface rounded-xl shadow-lg p-2";
}

export function dropdownItemClass(active: boolean, _theme: ThemeId): string {
  return active
    ? "text-aether bg-aether/10"
    : "text-slate-400 hover:text-slate-100 hover:bg-[#161B24]";
}

export function navGroupButtonClass(active: boolean, theme: ThemeId): string {
  const base =
    "flex items-center gap-1.5 px-3 py-2 text-sm font-medium rounded-lg transition-all cursor-pointer border-0 bg-transparent";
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
      return `${base} border-[#1F2937] bg-[#11151C] text-slate-200`;
  }
}
