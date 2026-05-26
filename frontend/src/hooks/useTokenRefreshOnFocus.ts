// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef } from "react";
import { tokenExpiresWithinMs } from "@/auth/jwtExp";
import { refreshAuthSession } from "@/services/api";
import { useAuthStore } from "@/stores/auth";

const REFRESH_WINDOW_MS = 10 * 60 * 1000;
const MIN_INTERVAL_MS = 60 * 1000;

/** Silently refresh an expiring session when the user returns to the tab. */
export function useTokenRefreshOnFocus() {
  const token = useAuthStore((s) => s.token);
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const lastRefreshRef = useRef(0);

  useEffect(() => {
    if (!isAuthenticated) return;

    const tryRefresh = () => {
      if (document.visibilityState !== "visible") return;
      if (!tokenExpiresWithinMs(token, REFRESH_WINDOW_MS)) return;
      const now = Date.now();
      if (now - lastRefreshRef.current < MIN_INTERVAL_MS) return;
      lastRefreshRef.current = now;
      void refreshAuthSession();
    };

    document.addEventListener("visibilitychange", tryRefresh);
    window.addEventListener("focus", tryRefresh);
    return () => {
      document.removeEventListener("visibilitychange", tryRefresh);
      window.removeEventListener("focus", tryRefresh);
    };
  }, [isAuthenticated, token]);
}
