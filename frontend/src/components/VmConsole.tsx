// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState, useCallback, lazy, Suspense } from "react";
import { Terminal } from "xterm";
import { FitAddon } from "xterm-addon-fit";
import { WebLinksAddon } from "xterm-addon-web-links";
import "xterm/css/xterm.css";
import { useConsoleSocket } from "@/hooks/useConsoleSocket";
import { Monitor, TerminalSquare, KeyRound } from "lucide-react";

const VNCModal = lazy(() => import("./vm/VNCModal"));

interface VmConsoleProps {
  vmId: string;
  vmName?: string;
  /** Pre-select a console tab, e.g. deep-linked from the create-VM "Connect" step. */
  initialConsoleType?: "serial" | "vnc" | "ssh";
}

export default function VmConsole({ vmId, vmName, initialConsoleType }: VmConsoleProps) {
  const terminalRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const [term, setTerm] = useState<Terminal | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [connectKey, setConnectKey] = useState(0);
  const [consoleType, setConsoleType] = useState<"serial" | "vnc" | "ssh">(
    initialConsoleType || "serial",
  );
  const [showVnc, setShowVnc] = useState(initialConsoleType === "vnc");

  const isTerminalTab = consoleType === "serial" || consoleType === "ssh";

  // Initialize terminal once per xterm-based tab (serial, ssh); VNC uses its own canvas.
  useEffect(() => {
    if (!terminalRef.current || !isTerminalTab) return;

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
    setTerm(term);

    const handleResize = () => fitAddon.fit();
    window.addEventListener("resize", handleResize);

    return () => {
      window.removeEventListener("resize", handleResize);
      term.dispose();
      termRef.current = null;
      setTerm(null);
    };
  }, [isTerminalTab, consoleType]);

  useConsoleSocket({
    vmId,
    consoleType: consoleType === "ssh" ? "ssh" : "serial",
    term: isTerminalTab ? term : null,
    active: isTerminalTab,
    connectKey,
    setConnected,
    setError,
  });

  const handleReconnect = useCallback(() => {
    setError(null);
    termRef.current?.clear();
    setConnectKey((k) => k + 1);
  }, []);

  const selectTab = (type: "serial" | "vnc" | "ssh") => {
    setConsoleType(type);
    setShowVnc(type === "vnc");
    setConnected(false);
    setError(null);
  };

  return (
    <div className="card-surface overflow-hidden">
      {/* Console type tabs + status bar */}
      <div className="bg-slate-900/80 px-4 py-2 flex items-center justify-between border-b border-slate-700/50">
        <div className="flex items-center gap-4">
          {/* Console type toggle */}
          <div className="flex items-center bg-slate-800/60 rounded-lg p-0.5">
            <button
              onClick={() => selectTab("serial")}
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
              onClick={() => selectTab("vnc")}
              className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                consoleType === "vnc"
                  ? "bg-primary-600/20 text-primary-400"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <Monitor className="h-3.5 w-3.5" />
              VNC
            </button>
            <button
              onClick={() => selectTab("ssh")}
              className={`flex items-center gap-1.5 px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                consoleType === "ssh"
                  ? "bg-primary-600/20 text-primary-400"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <KeyRound className="h-3.5 w-3.5" />
              SSH
            </button>
          </div>

          {isTerminalTab && (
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
          {error && isTerminalTab && <span className="text-xs text-danger">{error}</span>}
          {!connected && isTerminalTab && (
            <button onClick={handleReconnect} className="btn-secondary text-xs">
              Reconnect
            </button>
          )}
        </div>
      </div>

      {consoleType === "ssh" && (
        <div className="px-4 pt-3 text-xs text-slate-400">
          Uses a fresh, single-session key pushed to the guest for this connection only --
          requires the VM's guest agent to be up (usually within a minute or two of boot).
        </div>
      )}

      {/* Serial/SSH terminal */}
      {isTerminalTab && <div ref={terminalRef} className="p-4" style={{ height: "500px" }} />}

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
            onClose={() => selectTab("serial")}
          />
        </Suspense>
      )}
    </div>
  );
}
