// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ThemeId } from "@/stores/theme";

export function navbarShellClass(_theme: ThemeId): string {
  return "ed-nav";
}

export function dropdownSurfaceClass(_theme: ThemeId): string {
  return "nav-dropdown-surface rounded-xl shadow-lg p-2";
}

export function dropdownItemClass(active: boolean, _theme: ThemeId): string {
  return active
    ? "text-[var(--ed-accent)] bg-[color-mix(in_srgb,var(--ed-accent)_12%,transparent)]"
    : "text-[var(--ed-ink-secondary)] hover:text-[var(--ed-ink)] hover:bg-[var(--ed-hairline)]";
}

export function navGroupButtonClass(active: boolean, _theme: ThemeId): string {
  const base =
    "flex items-center gap-1.5 px-3 py-2 text-sm font-medium rounded-lg transition-all cursor-pointer border-0 bg-transparent";
  return `${base} ${active ? "text-[var(--ed-ink)]" : "text-[var(--ed-ink-secondary)] hover:text-[var(--ed-ink)]"}`;
}

export function themeSelectClass(_theme: ThemeId): string {
  return "rounded-lg border border-[var(--ed-border-strong)] bg-[var(--ed-bg-alt)] px-2 py-1 text-xs text-[var(--ed-ink)] outline-none focus-visible:ring-2 focus-visible:ring-[var(--ed-accent)]/40";
}
