// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { AlertTriangle, Bell, CheckCircle, Info } from "lucide-react";
import { useToastStore } from "@/stores/toast";

function timeAgo(ts: number): string {
  const s = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (s < 60) return `${s}s ago`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  return `${h}h ago`;
}

/** Toast history (capped 20, see stores/toast.ts) — IncidentBanner feeds into the same
 * history/badge on genuine incident transitions (see its lastSignature tracking), so this
 * and the banner are one underlying notification feed rather than two disconnected ones. */
export default function NotificationBell() {
  const history = useToastStore((s) => s.history);
  const lastSeenAt = useToastStore((s) => s.lastSeenAt);
  const markSeen = useToastStore((s) => s.markSeen);
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState({ top: 0, right: 0 });
  const rootRef = useRef<HTMLDivElement>(null);
  const btnRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, []);

  const unread = history.filter((h) => h.createdAt > lastSeenAt).length;

  const toggleOpen = () => {
    if (!open && btnRef.current) {
      const rect = btnRef.current.getBoundingClientRect();
      setCoords({ top: rect.bottom + 8, right: window.innerWidth - rect.right });
    }
    setOpen((v) => {
      const next = !v;
      if (next) markSeen();
      return next;
    });
  };

  return (
    <div ref={rootRef} className="relative shrink-0">
      <button
        ref={btnRef}
        type="button"
        onClick={toggleOpen}
        className="nav-icon-glass h-8 w-8 rounded-lg border border-[#1F2937] hover:border-primary-500/30 flex items-center justify-center transition-colors text-slate-400 hover:text-slate-200 relative"
        title="Notifications"
        aria-label="Notifications"
        aria-expanded={open}
      >
        <Bell className="w-4 h-4" />
        {unread > 0 && (
          <span className="absolute -top-0.5 -right-0.5 h-3.5 w-3.5 rounded-full bg-primary-500 text-[9px] leading-[14px] text-white text-center font-semibold">
            {unread > 9 ? "9+" : unread}
          </span>
        )}
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className="w-80 nav-dropdown-surface rounded-xl shadow-2xl p-2 z-[60] max-h-96 overflow-y-auto"
        >
          <p className="px-2 py-1 text-[10px] uppercase tracking-wider text-slate-500 font-semibold">
            Notifications
          </p>
          {history.length === 0 ? (
            <p className="px-2 py-4 text-sm text-slate-500 text-center">Nothing yet</p>
          ) : (
            history.map((h) => {
              const Icon = h.type === "success" ? CheckCircle : h.type === "error" ? AlertTriangle : Info;
              const color =
                h.type === "success" ? "text-success" : h.type === "error" ? "text-danger" : "text-info";
              return (
                <div key={h.id} className="flex items-start gap-2.5 px-2 py-2 rounded-lg">
                  <Icon className={`h-4 w-4 shrink-0 mt-0.5 ${color}`} />
                  <div className="min-w-0 flex-1">
                    <p className="text-sm text-slate-200 leading-snug">{h.message}</p>
                    <p className="text-[10px] text-slate-500 mt-0.5">{timeAgo(h.createdAt)}</p>
                  </div>
                </div>
              );
            })
          )}
        </div>
      )}
    </div>
  );
}
