import { useEffect, useRef, useState } from "react";
import { Terminal } from "xterm";
import { FitAddon } from "xterm-addon-fit";
import { WebLinksAddon } from "xterm-addon-web-links";
import "xterm/css/xterm.css";

interface VmConsoleProps {
  vmId: string;
}

export default function VmConsole({ vmId }: VmConsoleProps) {
  const terminalRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);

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

  useEffect(() => {
    const term = termRef.current;
    if (!term) return;

    term.writeln("Connecting to VM console...");

    const wsUrl = `${import.meta.env.VITE_WS_URL || "ws://localhost:8080"}/api/v1/vms/${vmId}/console?type=serial`;

    // Add auth token to WebSocket URL via protocol header
    const stored = localStorage.getItem("kubevm-auth");
    let token = "";
    if (stored) {
      try {
        token = JSON.parse(stored).state?.token || "";
      } catch {
        // ignore
      }
    }

    const ws = new WebSocket(wsUrl, token ? [`base64url.bearer.authorization.k8s.io.${btoa(token)}`] : []);
    ws.binaryType = "arraybuffer";
    wsRef.current = ws;

    ws.onopen = () => {
      term.writeln("\x1b[32mWebSocket connected\x1b[0m");
    };

    ws.onmessage = (event) => {
      if (typeof event.data === "string") {
        // JSON status messages from our proxy
        try {
          const msg = JSON.parse(event.data);
          if (msg.status === "connected") {
            setConnected(true);
            setError(null);
            term.writeln(`\x1b[32mConsole ready: ${msg.vm}\x1b[0m`);
            term.writeln("");
          } else if (msg.status === "error") {
            setError(msg.message);
            term.writeln(`\x1b[31mError: ${msg.message}\x1b[0m`);
          }
        } catch {
          // Plain text from console
          term.write(event.data);
        }
      } else if (event.data instanceof ArrayBuffer) {
        // Binary data from KubeVirt console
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

    // Send terminal input to WebSocket
    const disposable = term.onData((data) => {
      if (ws.readyState === WebSocket.OPEN) {
        ws.send(data);
      }
    });

    return () => {
      disposable.dispose();
      ws.close();
      wsRef.current = null;
    };
  }, [vmId]);

  const handleReconnect = () => {
    setError(null);
    // Force re-mount by toggling a key - just close and reopen
    wsRef.current?.close();
    termRef.current?.clear();
    // Trigger the effect again
    const term = termRef.current;
    if (!term) return;

    term.writeln("Reconnecting...");
    const wsUrl = `${import.meta.env.VITE_WS_URL || "ws://localhost:8080"}/api/v1/vms/${vmId}/console?type=serial`;
    const stored = localStorage.getItem("kubevm-auth");
    let token = "";
    if (stored) {
      try {
        token = JSON.parse(stored).state?.token || "";
      } catch {
        // ignore
      }
    }

    const ws = new WebSocket(wsUrl, token ? [`base64url.bearer.authorization.k8s.io.${btoa(token)}`] : []);
    ws.binaryType = "arraybuffer";
    wsRef.current = ws;

    ws.onopen = () => term.writeln("\x1b[32mReconnected\x1b[0m");
    ws.onmessage = (event) => {
      if (typeof event.data === "string") {
        try {
          const msg = JSON.parse(event.data);
          if (msg.status === "connected") {
            setConnected(true);
            setError(null);
            term.writeln(`\x1b[32mConsole ready: ${msg.vm}\x1b[0m\r\n`);
          } else if (msg.status === "error") {
            setError(msg.message);
            term.writeln(`\x1b[31mError: ${msg.message}\x1b[0m`);
          }
        } catch {
          term.write(event.data);
        }
      } else if (event.data instanceof ArrayBuffer) {
        term.write(new TextDecoder().decode(new Uint8Array(event.data)));
      }
    };
    ws.onerror = () => {
      setConnected(false);
      setError("Connection error");
    };
    ws.onclose = () => setConnected(false);

    const disposable = term.onData((data) => {
      if (ws.readyState === WebSocket.OPEN) ws.send(data);
    });

    // Store disposable for cleanup
    return () => disposable.dispose();
  };

  return (
    <div className="bg-slate-800 rounded-lg border border-slate-700 overflow-hidden">
      <div className="bg-slate-700/50 px-4 py-2 flex items-center justify-between border-b border-slate-600">
        <div className="flex items-center gap-2">
          <span className="text-white font-medium">Console</span>
          <span
            className={`h-2 w-2 rounded-full ${connected ? "bg-green-500" : "bg-red-500"}`}
          />
          <span className="text-xs text-slate-400">
            {connected ? "Connected" : "Disconnected"}
          </span>
        </div>
        <div className="flex items-center gap-2">
          {error && (
            <span className="text-xs text-red-400">{error}</span>
          )}
          {!connected && (
            <button
              onClick={handleReconnect}
              className="px-3 py-1 text-xs bg-slate-600 text-white rounded hover:bg-slate-500 transition-colors"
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
