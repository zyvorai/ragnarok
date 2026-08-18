// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/**
 * Documents the icon-size scale already dominant across the app (by
 * Tailwind class frequency: h-4 w-4 base at 262 uses, h-3.5 w-3.5
 * compact/nav at 87, h-3 w-3 tiny at 35, descending h-5..h-20 for
 * hero/empty-state icons). Not a migration target for existing call
 * sites — new code should read from here instead of guessing a size.
 */
export const ICON_SIZE = {
  xs: 12, // h-3 w-3 — tiny, dense inline contexts
  sm: 14, // h-3.5 w-3.5 — compact/nav
  base: 16, // h-4 w-4 — default, most components
  md: 20, // h-5 w-5
  lg: 24, // h-6 w-6
  xl: 28, // h-7 w-7
  "2xl": 32, // h-8 w-8
  "3xl": 36, // h-9 w-9
  hero: 48, // h-12 w-12
  "hero-lg": 64, // h-16 w-16
  "hero-xl": 80, // h-20 w-20
} as const;

export type IconSizeKey = keyof typeof ICON_SIZE;

/** Tailwind `h-{n} w-{n}` class for a given icon size key. */
export const ICON_SIZE_CLASS: Record<IconSizeKey, string> = {
  xs: "h-3 w-3",
  sm: "h-3.5 w-3.5",
  base: "h-4 w-4",
  md: "h-5 w-5",
  lg: "h-6 w-6",
  xl: "h-7 w-7",
  "2xl": "h-8 w-8",
  "3xl": "h-9 w-9",
  hero: "h-12 w-12",
  "hero-lg": "h-16 w-16",
  "hero-xl": "h-20 w-20",
};
