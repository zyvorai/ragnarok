// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Secure Dark Professional form control (see machina-themes.css .input-field). */
export const INPUT_FIELD_CLASS = "input-field w-full";

/** Read-only / disabled field variant. */
export const INPUT_FIELD_READONLY_CLASS =
  "input-field w-full opacity-70 cursor-not-allowed";

/** Secure solid panel (see secure-design.css .dash-card). */
export const CARD_SURFACE_CLASS = "dash-card rounded-xl p-4";

/** Compact inline panel. */
export const PANEL_CARD_CLASS = "card-surface p-4";

/** Table wrapper with flush card + hover rail. */
export const TABLE_CONTAINER_CLASS = "dash-card-flush overflow-hidden";

/** Filter / toolbar bar. */
export const SURFACE_PANEL_CLASS = "surface-panel rounded-xl p-4";

/** Standard table header cell. */
export const TABLE_TH_CLASS = "table-header px-6 py-3 text-left";

/**
 * Hover-reveal row actions (see VmList.tsx's original use of this idiom).
 * Requires `group` on the row element; `focus-within` keeps actions
 * reachable via keyboard/touch, not just mouse hover.
 */
export const ROW_ACTIONS_CLASS =
  "flex items-center gap-1 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100";
