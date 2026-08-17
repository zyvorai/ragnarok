// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";

export interface PollingStatus {
  /** Timestamp (Date.now()) of the last *successful* poll, or null before
   * the first one completes. */
  lastUpdatedAt: number | null;
  /** The error from the most recent failed poll, or null. Cleared on the
   * next successful poll -- a transient blip doesn't stay flagged forever. */
  error: unknown;
}

/**
 * Custom hook that polls at a given interval, pausing when the tab is not visible.
 * @param callback - async function to call on each interval
 * @param intervalMs - polling interval in milliseconds
 * @param enabled - whether polling should be active
 * @returns { lastUpdatedAt, error } -- previously polling failures were
 * silently swallowed with no way for a caller to notice; this still never
 * lets a failure kill the loop, but now surfaces it instead of discarding
 * it. Callers that don't need this can ignore the return value as before.
 */
export function usePolling(
  callback: () => void | Promise<void>,
  intervalMs: number,
  enabled = true,
): PollingStatus {
  const savedCallback = useRef(callback);
  const [status, setStatus] = useState<PollingStatus>({ lastUpdatedAt: null, error: null });

  // Keep the callback ref up to date
  useEffect(() => {
    savedCallback.current = callback;
  }, [callback]);

  useEffect(() => {
    if (!enabled) return;

    let timeoutId: ReturnType<typeof setTimeout> | null = null;
    let cancelled = false;

    const runOnce = async () => {
      try {
        await savedCallback.current();
        if (!cancelled) setStatus({ lastUpdatedAt: Date.now(), error: null });
      } catch (err) {
        if (!cancelled) setStatus((prev) => ({ ...prev, error: err }));
      }
    };

    const poll = async () => {
      await runOnce();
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
          await runOnce();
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

  return status;
}
