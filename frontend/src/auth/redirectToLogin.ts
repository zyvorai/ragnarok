// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export type LoginRedirectReason = "session_expired" | "signed_out";

const AUTH_PATHS = ["/login", "/auth/callback"];

export function isAuthPath(pathname: string): boolean {
  return AUTH_PATHS.some((p) => pathname === p || pathname.startsWith(`${p}/`));
}

/** Full-page redirect when session cannot be refreshed (used outside React). */
export function redirectToLogin(reason?: LoginRedirectReason): void {
  if (isAuthPath(window.location.pathname)) return;
  const qs = reason ? `?reason=${reason}` : "";
  window.location.assign(`/login${qs}`);
}
