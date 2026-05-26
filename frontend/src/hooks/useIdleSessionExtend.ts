// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef } from "react";

const ACTIVITY_EVENTS = ["mousedown", "keydown", "touchstart"] as const;
const MIN_INTERVAL_MS = 2 * 60 * 1000;

/** Silently refresh the session on user activity while the expiry warning is visible. */
export function useIdleSessionExtend(
  active: boolean,
  onExtend: () => Promise<boolean>,
) {
  const lastExtendRef = useRef(0);
  const extendingRef = useRef(false);

  useEffect(() => {
    if (!active) return;

    const tryExtend = (event: Event) => {
      const target = event.target;
      if (target instanceof Element && target.closest("[data-session-expiry-banner]")) {
        return;
      }
      const now = Date.now();
      if (extendingRef.current || now - lastExtendRef.current < MIN_INTERVAL_MS) return;
      extendingRef.current = true;
      void onExtend()
        .then((ok) => {
          if (ok) lastExtendRef.current = Date.now();
        })
        .finally(() => {
          extendingRef.current = false;
        });
    };

    for (const event of ACTIVITY_EVENTS) {
      window.addEventListener(event, tryExtend, { passive: true });
    }
    return () => {
      for (const event of ACTIVITY_EVENTS) {
        window.removeEventListener(event, tryExtend);
      }
    };
  }, [active, onExtend]);
}
