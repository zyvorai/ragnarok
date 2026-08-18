// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/**
 * Compose conditional Tailwind classes, resolving conflicting utilities
 * (e.g. `cn("p-2", condition && "p-4")` keeps p-4 instead of emitting
 * both). Use for new code going forward — not a mandate to retrofit
 * existing hand-written ternary class strings.
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
