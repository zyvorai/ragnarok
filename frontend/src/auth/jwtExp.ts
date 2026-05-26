// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Decode JWT payload (no signature verification — client-side expiry hint only). */
export function decodeJwtPayload(token: string): Record<string, unknown> | null {
  const parts = token.split(".");
  if (parts.length !== 3) return null;
  try {
    const base64 = parts[1].replace(/-/g, "+").replace(/_/g, "/");
    const padded = base64.padEnd(base64.length + ((4 - (base64.length % 4)) % 4), "=");
    const json = atob(padded);
    return JSON.parse(json) as Record<string, unknown>;
  } catch {
    return null;
  }
}

/** Token expiry as Unix ms, or null when not a JWT / no exp claim. */
export function tokenExpiresAtMs(token: string | null | undefined): number | null {
  if (!token) return null;
  const payload = decodeJwtPayload(token);
  const exp = payload?.exp;
  if (typeof exp !== "number" || !Number.isFinite(exp)) return null;
  return exp * 1000;
}

/** True when the token expires within `withinMs` (still valid now). */
export function tokenExpiresWithinMs(
  token: string | null | undefined,
  withinMs: number,
): boolean {
  const expiresAt = tokenExpiresAtMs(token);
  if (expiresAt == null) return false;
  const msLeft = expiresAt - Date.now();
  return msLeft > 0 && msLeft <= withinMs;
}
