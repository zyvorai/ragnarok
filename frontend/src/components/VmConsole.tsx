// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState, useCallback, lazy, Suspense } from "react";
import { Terminal } from "xterm";
import { FitAddon } from "xterm-addon-fit";
import { WebLinksAddon } from "xterm-addon-web-links";
import "xterm/css/xterm.css";
import { AUTH_STORAGE_KEY } from "@/stores/auth";
import { Monitor, TerminalSquare } from "lucide-react";

const VNCModal = lazy(() => import("./vm/VNCModal"));

function stripControlChars(value: string): string {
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

interface VmConsoleProps {
  vmId: string;
  vmName?: string;
}

export default function VmConsole({ vmId, vmName }: VmConsoleProps) {
  const terminalRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const disposableRef = useRef<{ dispose: () => void } | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [connectKey, setConnectKey] = useState(0);
  const [consoleType, setConsoleType] = useState<"serial" | "vnc">("serial");
  const [showVnc, setShowVnc] = useState(false);

  // Initialize terminal once
  useEffect(() => {
    if (!terminalRef.current || consoleType !== "serial") return;

    const term = new Terminal({
      cursorBlink: true,
      fontSize: 14,
      fontFamily: 'Menlo, Monaco, "Courier New", monospace',
      theme: {
        background: "#1e293b",
        foreground: "#e2e8f0",
        cursor: "#60a5fa",
      },
    });

    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.loadAddon(new WebLinksAddon());

    term.open(terminalRef.current);
    fitAddon.fit();
    termRef.current = term;

    const handleResize = () => fitAddon.fit();
    window.addEventListener("resize", handleResize);

    return () => {
      window.removeEventListener("resize", handleResize);
      term.dispose();
      termRef.current = null;
    };
  }, [consoleType]);

  // Connect/reconnect WebSocket for serial console
  useEffect(() => {
    if (consoleType !== "serial") return;
    const term = termRef.current;
    if (!term) return;

    term.writeln("Connecting to VM console...");

    const wsBase = import.meta.env.VITE_WS_URL
      || `${window.location.protocol === "https:" ? "wss:" : "ws:"}//${window.location.host}`;

    let token = "";
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    if (stored) {
      try { token = JSON.parse(stored).state?.token || ""; } catch { /* */ }
    }

    const wsUrl = `${wsBase}/api/v1/vms/${encodeURIComponent(vmId)}/console?type=serial${token ? `&token=${encodeURIComponent(token)}` : ""}`;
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
  }, [vmId, connectKey, consoleType]);

  const handleReconnect = useCallback(() => {
    setError(null);
    wsRef.current?.close();
    termRef.current?.clear();
    setConnectKey((k) => k + 1);
  }, []);

  return (
    <div className="card-surface overflow-hidden">
      {/* Console type tabs + status bar */}
      <div className="bg-slate-900/80 px-4 py-2 flex items-center justify-between border-b border-slate-700/50">
        <div className="flex items-center gap-4">
          {/* Console type toggle */}
          <div className="flex items-center bg-slate-800/60 rounded-lg p-0.5">
            <button
              onClick={() => { setConsoleType("serial"); setShowVnc(false); }}
              className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                consoleType === "serial"
                  ? "bg-primary-600/20 text-primary-400"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <TerminalSquare className="h-3.5 w-3.5" />
              Serial
            </button>
            <button
              onClick={() => { setConsoleType("vnc"); setShowVnc(true); }}
              className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                consoleType === "vnc"
                  ? "bg-primary-600/20 text-primary-400"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <Monitor className="h-3.5 w-3.5" />
              VNC
            </button>
          </div>

          {consoleType === "serial" && (
            <div className="flex items-center gap-2">
              <span
                className={`h-2 w-2 rounded-full ${connected ? "bg-success" : "bg-danger"}`}
              />
              <span className="text-xs text-slate-400">
                {connected ? "Connected" : "Disconnected"}
              </span>
            </div>
          )}
        </div>

        <div className="flex items-center gap-2">
          {error && consoleType === "serial" && (
            <span className="text-xs text-danger">{error}</span>
          )}
          {!connected && consoleType === "serial" && (
            <button
              onClick={handleReconnect}
              className="btn-secondary text-xs"
            >
              Reconnect
            </button>
          )}
        </div>
      </div>

      {/* Serial terminal */}
      {consoleType === "serial" && (
        <div ref={terminalRef} className="p-4" style={{ height: "500px" }} />
      )}

      {/* VNC modal */}
      {showVnc && (
        <Suspense
          fallback={
            <div className="flex items-center justify-center py-20">
              <div className="w-8 h-8 border-2 border-primary-500 border-t-transparent rounded-full animate-spin" />
            </div>
          }
        >
          <VNCModal
            vmId={vmId}
            vmName={vmName || vmId}
            onClose={() => { setShowVnc(false); setConsoleType("serial"); }}
          />
        </Suspense>
      )}
    </div>
  );
}
