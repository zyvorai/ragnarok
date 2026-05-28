// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Loader2, Wifi, WifiOff } from "lucide-react";
import { useSseConnectionStore } from "@/stores/sseConnection";

/** Live SSE connection pill for the top nav (Machina-style). */
export default function ConnectionStatus() {
  const connection = useSseConnectionStore((s) => s.connection);

  const isLive = connection === "live";
  const isConnecting = connection === "connecting";

  const title = isLive
    ? "Live updates from /api/v1/events/stream"
    : isConnecting
      ? "Connecting to event stream…"
      : "Event stream unavailable — try refreshing after sign-in";

  const ariaLabel = isLive
    ? "Live: real-time updates connected"
    : isConnecting
      ? "Connecting to real-time updates"
      : "Offline: real-time updates unavailable";

  return (
    <div
      role="status"
      aria-live="polite"
      aria-label={ariaLabel}
      title={title}
      className={`flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium transition-all border ${
        isLive
          ? "bg-emerald-500/10 text-emerald-400 border-emerald-500/20"
          : isConnecting
            ? "bg-amber-500/10 text-amber-300 border-amber-500/25"
            : "bg-red-500/10 text-red-400 border-red-500/20"
      }`}
    >
      {isLive ? (
        <>
          <div className="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse-dot" />
          <Wifi className="w-3 h-3 shrink-0" aria-hidden />
          <span className="whitespace-nowrap max-[520px]:sr-only">Live</span>
        </>
      ) : isConnecting ? (
        <>
          <Loader2 className="w-3 h-3 shrink-0 animate-spin" aria-hidden />
          <Wifi className="w-3 h-3 shrink-0 opacity-60" aria-hidden />
          <span className="whitespace-nowrap max-[520px]:sr-only">Connecting</span>
        </>
      ) : (
        <>
          <div className="w-1.5 h-1.5 rounded-full bg-red-400" />
          <WifiOff className="w-3 h-3 shrink-0" aria-hidden />
          <span className="whitespace-nowrap max-[520px]:sr-only">Offline</span>
        </>
      )}
    </div>
  );
}
