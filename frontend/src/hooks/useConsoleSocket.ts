// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef } from "react";
import type { Terminal } from "xterm";
import { AUTH_STORAGE_KEY } from "@/stores/auth";

export function stripControlChars(value: string): string {
  return Array.from(value)
    .filter((ch) => {
      const code = ch.charCodeAt(0);
      if (code < 0x20) return false;
      if (code === 0x7f) return false;
      if (code >= 0x80 && code <= 0x9f) return false;
      return true;
    })
    .join("");
}

interface UseConsoleSocketOptions {
  vmId: string;
  /** Backend `?type=` query value -- xterm-based console types only (VNC uses its own RFB modal). */
  consoleType: "serial" | "ssh";
  term: Terminal | null;
  /** Only connects while true -- lets the caller gate the socket on tab selection. */
  active: boolean;
  /** Bump to force a reconnect. */
  connectKey: number;
  setConnected: (connected: boolean) => void;
  setError: (message: string | null) => void;
}

/**
 * Owns a single xterm.js console WebSocket's lifecycle (connect, pipe data both ways,
 * reconnect on `connectKey` change, clean up on unmount/tab switch). Shared by the
 * serial and SSH console tabs in VmConsole.tsx -- VNC is RFB, not a terminal stream, so
 * it stays on its own modal/component.
 */
export function useConsoleSocket({
  vmId,
  consoleType,
  term,
  active,
  connectKey,
  setConnected,
  setError,
}: UseConsoleSocketOptions) {
  const wsRef = useRef<WebSocket | null>(null);
  const disposableRef = useRef<{ dispose: () => void } | null>(null);

  useEffect(() => {
    if (!active || !term) return;

    term.writeln(`Connecting to VM ${consoleType} console...`);

    const wsBase =
      import.meta.env.VITE_WS_URL ||
      `${window.location.protocol === "https:" ? "wss:" : "ws:"}//${window.location.host}`;

    let token = "";
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    if (stored) {
      try {
        token = JSON.parse(stored).state?.token || "";
      } catch {
        /* */
      }
    }

    const wsUrl = `${wsBase}/api/v1/vms/${encodeURIComponent(vmId)}/console?type=${consoleType}${
      token ? `&token=${encodeURIComponent(token)}` : ""
    }`;
    const ws = new WebSocket(wsUrl);
    ws.binaryType = "arraybuffer";
    wsRef.current = ws;

    ws.onopen = () => {
      term.writeln("\x1b[32mWebSocket connected\x1b[0m");
    };

    ws.onmessage = (event) => {
      if (typeof event.data === "string") {
        try {
          const msg = JSON.parse(event.data);
          if (msg.status === "connected") {
            setConnected(true);
            setError(null);
            const safeVmName = typeof msg.vm === "string" ? stripControlChars(msg.vm) : "";
            term.writeln(`\x1b[32mConsole ready: ${safeVmName}\x1b[0m`);
            term.writeln("");
          } else if (msg.status === "error") {
            setError(msg.message);
            term.writeln(`\x1b[31mError: ${msg.message}\x1b[0m`);
          }
        } catch {
          term.write(event.data);
        }
      } else if (event.data instanceof ArrayBuffer) {
        const bytes = new Uint8Array(event.data);
        term.write(new TextDecoder().decode(bytes));
      }
    };

    ws.onerror = () => {
      term.writeln("\r\n\x1b[31mWebSocket error\x1b[0m");
      setConnected(false);
      setError("Connection error");
    };

    ws.onclose = (event) => {
      term.writeln(`\r\n\x1b[33mConnection closed${event.reason ? `: ${event.reason}` : ""}\x1b[0m`);
      setConnected(false);
    };

    disposableRef.current?.dispose();
    const disposable = term.onData((data) => {
      if (ws.readyState === WebSocket.OPEN) ws.send(data);
    });
    disposableRef.current = disposable;

    return () => {
      disposable.dispose();
      disposableRef.current = null;
      if (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING) ws.close();
      wsRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [vmId, consoleType, active, connectKey, term]);

  return wsRef;
}
