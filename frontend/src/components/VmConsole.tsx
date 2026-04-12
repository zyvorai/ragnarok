import { useEffect, useRef, useState, useCallback } from "react";
import { Terminal } from "xterm";
import { FitAddon } from "xterm-addon-fit";
import { WebLinksAddon } from "xterm-addon-web-links";
import "xterm/css/xterm.css";
import { AUTH_STORAGE_KEY } from "@/stores/auth";

interface VmConsoleProps {
  vmId: string;
}

export default function VmConsole({ vmId }: VmConsoleProps) {
  const terminalRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const disposableRef = useRef<{ dispose: () => void } | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Incrementing key to trigger reconnect via useEffect
  const [connectKey, setConnectKey] = useState(0);

  // Initialize terminal once
  useEffect(() => {
    if (!terminalRef.current) return;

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
  }, []);

  // Connect/reconnect WebSocket whenever vmId or connectKey changes
  useEffect(() => {
    const term = termRef.current;
    if (!term) return;

    term.writeln("Connecting to VM console...");

    const wsBase = import.meta.env.VITE_WS_URL
      || `${window.location.protocol === "https:" ? "wss:" : "ws:"}//${window.location.host}`;

    let token = "";
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    if (stored) {
      try {
        token = JSON.parse(stored).state?.token || "";
      } catch {
        // ignore
      }
    }

    // SECURITY NOTE: Passing the auth token as a query parameter exposes it in server
    // access logs, proxy logs, and browser history.  The WebSocket API does not support
    // custom headers, so the alternatives are:
    //   1. Use a subprotocol-based approach: new WebSocket(url, ['base64url.bearer.authorization.' + btoa(token)])
    //   2. Exchange the long-lived token for a short-lived ticket via a dedicated endpoint.
    // KubeVirt's VNC/serial proxy currently requires the query-param approach, so we keep
    // it here but ensure the token value comes from the persisted auth state (not raw user
    // input) and is always URL-encoded.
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
            // Sanitize VM name to prevent ANSI escape sequence injection
            const safeVmName = typeof msg.vm === 'string'
              ? msg.vm.replace(/[\x00-\x1f\x7f-\x9f]/g, '')
              : '';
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
        const text = new TextDecoder().decode(bytes);
        term.write(text);
      }
    };

    ws.onerror = () => {
      term.writeln("\r\n\x1b[31mWebSocket error\x1b[0m");
      setConnected(false);
      setError("Connection error");
    };

    ws.onclose = (event) => {
      term.writeln(
        `\r\n\x1b[33mConnection closed${event.reason ? `: ${event.reason}` : ""}\x1b[0m`,
      );
      setConnected(false);
    };

    // Clean up previous listener before adding a new one
    disposableRef.current?.dispose();
    const disposable = term.onData((data) => {
      if (ws.readyState === WebSocket.OPEN) {
        ws.send(data);
      }
    });
    disposableRef.current = disposable;

    return () => {
      disposable.dispose();
      disposableRef.current = null;
      if (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING) {
        ws.close();
      }
      wsRef.current = null;
    };
  }, [vmId, connectKey]);

  const handleReconnect = useCallback(() => {
    setError(null);
    wsRef.current?.close();
    termRef.current?.clear();
    setConnectKey((k) => k + 1);
  }, []);

  return (
    <div className="bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden">
      <div className="bg-surface-50 px-4 py-2 flex items-center justify-between border-b border-primary-700/20">
        <div className="flex items-center gap-2">
          <span className="text-white font-medium">Console</span>
          <span
            className={`h-2 w-2 rounded-full ${connected ? "bg-success" : "bg-danger"}`}
            aria-label={connected ? "Connected" : "Disconnected"}
          />
          <span className="text-xs text-slate-400">
            {connected ? "Connected" : "Disconnected"}
          </span>
        </div>
        <div className="flex items-center gap-2">
          {error && (
            <span className="text-xs text-danger" role="alert">
              {error}
            </span>
          )}
          {!connected && (
            <button
              onClick={handleReconnect}
              className="px-3 py-1 text-xs bg-surface-50 text-white rounded hover:bg-surface-100 transition-colors"
            >
              Reconnect
            </button>
          )}
        </div>
      </div>
      <div ref={terminalRef} className="p-4" style={{ height: "500px" }} />
    </div>
  );
}
