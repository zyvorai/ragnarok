// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useRef, useState } from "react";
import { tokenExpiresAtMs } from "@/auth/jwtExp";
import { refreshAuthSession } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import { useIdleSessionExtend } from "@/hooks/useIdleSessionExtend";

const WARN_BEFORE_MS = 5 * 60 * 1000;
const TICK_MS = 1000;

export function useSessionExpiryWarning() {
  const token = useAuthStore((s) => s.token);
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const [dismissedExp, setDismissedExp] = useState<number | null>(null);
  const [secondsLeft, setSecondsLeft] = useState<number | null>(null);
  const [extending, setExtending] = useState(false);
  const timerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const expiresAt = tokenExpiresAtMs(token);

  const syncCountdown = useCallback(() => {
    if (!expiresAt) {
      setSecondsLeft(null);
      return;
    }
    const msLeft = expiresAt - Date.now();
    if (msLeft <= 0) {
      setSecondsLeft(0);
      return;
    }
    setSecondsLeft(Math.ceil(msLeft / 1000));
  }, [expiresAt]);

  useEffect(() => {
    if (!isAuthenticated || !expiresAt) {
      setSecondsLeft(null);
      return;
    }
    syncCountdown();
    timerRef.current = setInterval(syncCountdown, TICK_MS);
    return () => {
      if (timerRef.current) clearInterval(timerRef.current);
    };
  }, [isAuthenticated, expiresAt, syncCountdown]);

  const msLeft = expiresAt ? expiresAt - Date.now() : null;
  const visible =
    isAuthenticated &&
    expiresAt != null &&
    msLeft != null &&
    msLeft > 0 &&
    msLeft <= WARN_BEFORE_MS &&
    dismissedExp !== expiresAt;

  const dismiss = useCallback(() => {
    if (expiresAt) setDismissedExp(expiresAt);
  }, [expiresAt]);

  const extendSession = useCallback(async () => {
    setExtending(true);
    try {
      const ok = await refreshAuthSession();
      if (ok) {
        setDismissedExp(null);
        setSecondsLeft(null);
      }
      return ok;
    } finally {
      setExtending(false);
    }
  }, []);

  const minutesLeft =
    secondsLeft != null ? Math.max(1, Math.ceil(secondsLeft / 60)) : null;

  useIdleSessionExtend(visible, extendSession);

  return {
    visible,
    secondsLeft,
    minutesLeft,
    extending,
    dismiss,
    extendSession,
  };
}
