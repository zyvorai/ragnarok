// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { Check, Cloud } from "lucide-react";
import { useClusterStore } from "@/stores/cluster";

/** Replaces the old bare <select> — same popover pattern as ThemePicker/
 * HelpMenu, since a multi-cluster ops tool deserves more visual weight
 * than a native select buried among a dozen other navbar controls. */
export default function ClusterSwitcher() {
  const clusters = useClusterStore((s) => s.clusters);
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const setSelectedClusterId = useClusterStore((s) => s.setSelectedClusterId);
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

  if (clusters.length === 0) return null;

  const current = clusters.find((c) => c.id === selectedClusterId);

  const toggleOpen = () => {
    if (!open && btnRef.current) {
      const rect = btnRef.current.getBoundingClientRect();
      setCoords({ top: rect.bottom + 8, right: window.innerWidth - rect.right });
    }
    setOpen((v) => !v);
  };

  return (
    <div ref={rootRef} className="relative shrink-0">
      <button
        ref={btnRef}
        type="button"
        onClick={toggleOpen}
        className="nav-icon-glass inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs text-slate-400 rounded-lg border border-[#1F2937] hover:border-primary-500/30 hover:text-slate-200 transition-colors max-w-[160px]"
        title="Switch cluster"
        aria-expanded={open}
      >
        <Cloud className="h-3.5 w-3.5 shrink-0" />
        <span className="truncate">{current?.name ?? "Default cluster"}</span>
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className="w-64 nav-dropdown-surface rounded-xl shadow-2xl p-2 z-[60]"
        >
          <p className="px-2 py-1 text-[10px] uppercase tracking-wider text-slate-500 font-semibold">
            Cluster
          </p>
          <button
            type="button"
            onClick={() => {
              setSelectedClusterId(null);
              setOpen(false);
            }}
            className={`flex w-full items-center gap-2 px-2 py-2 rounded-lg text-left text-sm transition-colors ${
              !selectedClusterId ? "bg-primary-600/20 text-primary-400" : "text-slate-300 hover:bg-slate-700/50"
            }`}
          >
            <span className="flex-1 min-w-0 truncate">Default cluster</span>
            {!selectedClusterId && <Check className="h-3.5 w-3.5 shrink-0" />}
          </button>
          {clusters.map((c) => (
            <button
              key={c.id}
              type="button"
              onClick={() => {
                setSelectedClusterId(c.id);
                setOpen(false);
              }}
              className={`flex w-full items-center gap-2 px-2 py-2 rounded-lg text-left text-sm transition-colors ${
                selectedClusterId === c.id ? "bg-primary-600/20 text-primary-400" : "text-slate-300 hover:bg-slate-700/50"
              }`}
            >
              <span className="flex-1 min-w-0 truncate">{c.name}</span>
              {selectedClusterId === c.id && <Check className="h-3.5 w-3.5 shrink-0" />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
