// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { X, Maximize2, Minimize2, Clipboard } from "lucide-react";
import RFB from "@novnc/novnc/lib/rfb";
import { AUTH_STORAGE_KEY } from "@/stores/auth";

interface VNCModalProps {
  vmId: string;
  vmName: string;
  onClose: () => void;
}

export default function VNCModal({ vmId, vmName, onClose }: VNCModalProps) {
  const canvasRef = useRef<HTMLDivElement>(null);
  const rfbRef = useRef<RFB | null>(null);
  const [status, setStatus] = useState<"connecting" | "connected" | "disconnected">("connecting");
  const [fullscreen, setFullscreen] = useState(false);

  useEffect(() => {
    if (!canvasRef.current) return;

    const wsProtocol = window.location.protocol === "https:" ? "wss:" : "ws:";
    const wsBase = import.meta.env.VITE_WS_URL || `${wsProtocol}//${window.location.host}`;

    let token = "";
    try {
      const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
      if (stored) token = JSON.parse(stored).state?.token || "";
    } catch { /* ignore */ }

    const wsUrl = `${wsBase}/api/v1/vms/${encodeURIComponent(vmId)}/console?type=vnc${token ? `&token=${encodeURIComponent(token)}` : ""}`;

    try {
      const rfb = new RFB(canvasRef.current, wsUrl, {
        wsProtocols: ["binary"],
      });

      rfb.scaleViewport = true;
      rfb.resizeSession = true;
      rfb.focusOnClick = true;

      rfb.addEventListener("connect", () => setStatus("connected"));
      rfb.addEventListener("disconnect", () => setStatus("disconnected"));

      rfbRef.current = rfb;
    } catch (e) {
      console.error("VNC connection failed:", e);
      setStatus("disconnected");
    }

    return () => {
      if (rfbRef.current) {
        rfbRef.current.disconnect();
        rfbRef.current = null;
      }
    };
  }, [vmId]);

  const sendCtrlAltDel = () => rfbRef.current?.sendCtrlAltDel();

  const clipboardPaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (rfbRef.current && text) rfbRef.current.clipboardPasteFrom(text);
    } catch { /* clipboard permission denied */ }
  };

  const toggleFullscreen = () => {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen();
      setFullscreen(true);
    } else {
      document.exitFullscreen();
      setFullscreen(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/90" onClick={onClose}>
      <div
        className="bg-surface-100 border border-primary-700/30 rounded-2xl shadow-2xl w-[92vw] h-[85vh] flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-4 py-2 bg-surface-50 border-b border-primary-700/30">
          <div className="flex items-center gap-3">
            <span className="text-sm font-semibold text-white">{vmName}</span>
            <span className="text-xs text-slate-500">VNC Console</span>
            <span className={`text-xs px-2 py-0.5 rounded-full ${
              status === "connected" ? "bg-green-500/20 text-green-400" :
              status === "connecting" ? "bg-yellow-500/20 text-yellow-400" :
              "bg-red-500/20 text-red-400"
            }`}>{status}</span>
          </div>
          <div className="flex items-center gap-1">
            <button onClick={sendCtrlAltDel} className="px-2 py-1 text-xs text-slate-300 hover:text-white hover:bg-surface-100 rounded transition-colors" title="Send Ctrl+Alt+Del">Ctrl+Alt+Del</button>
            <button onClick={clipboardPaste} className="p-1.5 text-slate-300 hover:text-white hover:bg-surface-100 rounded transition-colors" title="Paste from clipboard"><Clipboard className="w-3.5 h-3.5" /></button>
            <button onClick={toggleFullscreen} className="p-1.5 text-slate-300 hover:text-white hover:bg-surface-100 rounded transition-colors" title="Fullscreen">
              {fullscreen ? <Minimize2 className="w-3.5 h-3.5" /> : <Maximize2 className="w-3.5 h-3.5" />}
            </button>
            <button onClick={onClose} className="p-1.5 text-slate-400 hover:text-white hover:bg-red-500/20 rounded transition-colors ml-1"><X className="w-4 h-4" /></button>
          </div>
        </div>
        <div ref={canvasRef} className="flex-1 bg-black" style={{ overflow: "hidden" }}>
          {status === "disconnected" && (
            <div className="flex items-center justify-center h-full">
              <div className="text-center space-y-3">
                <p className="text-red-400 text-sm">VNC connection failed or disconnected</p>
                <p className="text-xs text-slate-400">The VM may not support VNC or the console proxy could not connect.</p>
                <button onClick={onClose} className="px-4 py-2 bg-surface-50 text-slate-300 rounded-lg text-sm hover:bg-surface-100 transition-colors">Close</button>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
