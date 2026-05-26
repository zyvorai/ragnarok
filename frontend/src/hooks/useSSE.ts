// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef } from "react";
import { AUTH_STORAGE_KEY } from "@/stores/auth";
import type { SseEvent } from "@/types";

/**
 * Hook that connects to the SSE event stream and dispatches events.
 * Automatically reconnects on error with exponential backoff.
 * Pauses when the tab is hidden.
 */
export function useSSE(onEvent: (event: SseEvent) => void) {
  const onEventRef = useRef(onEvent);
  onEventRef.current = onEvent;

  useEffect(() => {
    let eventSource: EventSource | null = null;
    let retryTimeout: ReturnType<typeof setTimeout>;
    let retryDelay = 1000;
    let closed = false;

    function getToken(): string | null {
      try {
        const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
        if (!stored) return null;
        return JSON.parse(stored)?.state?.token ?? null;
      } catch {
        return null;
      }
    }

    function connect() {
      if (closed) return;

      const token = getToken();
      if (!token) {
        // Not authenticated yet — retry later
        retryTimeout = setTimeout(connect, 5000);
        return;
      }

      const baseUrl = import.meta.env.VITE_API_URL || "";
      const url = `${baseUrl}/api/v1/events/stream?token=${encodeURIComponent(token)}`;

      eventSource = new EventSource(url);

      eventSource.onopen = () => {
        retryDelay = 1000; // Reset backoff on successful connection
      };

      eventSource.onmessage = (e) => {
        try {
          const event = JSON.parse(e.data);
          onEventRef.current(event);
        } catch {
          // Ignore malformed events
        }
      };

      eventSource.onerror = () => {
        eventSource?.close();
        eventSource = null;
        if (!closed) {
          retryTimeout = setTimeout(connect, retryDelay);
          retryDelay = Math.min(retryDelay * 2, 30000);
        }
      };
    }

    // Pause/resume on tab visibility
    function handleVisibility() {
      if (document.hidden) {
        eventSource?.close();
        eventSource = null;
      } else if (!eventSource && !closed) {
        connect();
      }
    }

    document.addEventListener("visibilitychange", handleVisibility);
    connect();

    return () => {
      closed = true;
      clearTimeout(retryTimeout);
      eventSource?.close();
      document.removeEventListener("visibilitychange", handleVisibility);
    };
  }, []);
}
