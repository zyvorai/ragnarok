// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { isAuthPath } from "./redirectToLogin";

/** Prevent open redirects — only same-origin relative paths. */
export function safeRedirectPath(raw: unknown, fallback = "/"): string {
  if (typeof raw !== "string" || raw.length === 0) return fallback;
  if (!raw.startsWith("/") || raw.startsWith("//")) return fallback;
  if (raw.includes("://") || raw.includes("\\")) return fallback;
  const pathOnly = raw.split("?")[0]?.split("#")[0] ?? raw;
  if (isAuthPath(pathOnly)) return fallback;
  return raw;
}

export function buildLoginRedirectFrom(location: {
  pathname: string;
  search: string;
  hash: string;
}): string {
  return safeRedirectPath(`${location.pathname}${location.search}${location.hash}`);
}

/** Trim username; passwords are not altered. */
export function normalizeLoginUsername(value: string): string {
  return value.trim();
}

export function isLoginFormValid(username: string, password: string): boolean {
  return normalizeLoginUsername(username).length > 0 && password.length > 0;
}
