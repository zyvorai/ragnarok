// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef } from "react";

/**
 * Custom hook that polls at a given interval, pausing when the tab is not visible.
 * @param callback - async function to call on each interval
 * @param intervalMs - polling interval in milliseconds
 * @param enabled - whether polling should be active
 */
export function usePolling(
  callback: () => void | Promise<void>,
  intervalMs: number,
  enabled = true,
) {
  const savedCallback = useRef(callback);

  // Keep the callback ref up to date
  useEffect(() => {
    savedCallback.current = callback;
  }, [callback]);

  useEffect(() => {
    if (!enabled) return;

    let timeoutId: ReturnType<typeof setTimeout> | null = null;
    let cancelled = false;

    const poll = async () => {
      try {
        await savedCallback.current();
      } catch {
        // Swallow polling errors
      }
      if (!cancelled) {
        timeoutId = setTimeout(poll, intervalMs);
      }
    };

    const start = (immediate = false) => {
      if (timeoutId) return;
      timeoutId = setTimeout(poll, immediate ? 0 : intervalMs);
    };

    const stop = () => {
      if (timeoutId) {
        clearTimeout(timeoutId);
        timeoutId = null;
      }
    };

    const handleVisibilityChange = () => {
      if (document.hidden) {
        stop();
      } else {
        // Fetch on return, then restart polling chain after completion
        stop();
        const run = async () => {
          try { await savedCallback.current(); } catch { /* swallow */ }
          if (!cancelled) {
            timeoutId = setTimeout(poll, intervalMs);
          }
        };
        run();
      }
    };

    // Always fetch once on mount so data loads even if the tab starts hidden
    // (background tab, deep link, restored session); the interval loop still
    // pauses while hidden and resumes via visibilitychange below.
    start(true);

    document.addEventListener("visibilitychange", handleVisibilityChange);

    return () => {
      cancelled = true;
      stop();
      document.removeEventListener("visibilitychange", handleVisibilityChange);
    };
  }, [intervalMs, enabled]);
}
