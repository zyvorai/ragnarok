// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { pingBackend, reachabilityFromPing, type BackendReachability } from "@/auth/pingBackend";

export function useLoginReachability() {
  const [status, setStatus] = useState<BackendReachability>("checking");

  const check = useCallback(async () => {
    setStatus("checking");
    const controller = new AbortController();
    const timeout = window.setTimeout(() => controller.abort(), 8000);
    try {
      const result = await pingBackend(controller.signal);
      setStatus(reachabilityFromPing(result));
    } finally {
      window.clearTimeout(timeout);
    }
  }, []);

  useEffect(() => {
    void check();
  }, [check]);

  useEffect(() => {
    const onVisible = () => {
      if (
        document.visibilityState === "visible" &&
        (status === "offline" || status === "degraded")
      ) {
        void check();
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  }, [status, check]);

  return { status, retry: check };
}
