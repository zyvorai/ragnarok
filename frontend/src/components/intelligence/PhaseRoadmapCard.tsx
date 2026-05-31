// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Map } from "lucide-react";
import { getPhaseCatalog } from "@/services/api";
import type { PhaseCatalog, PhaseEntry } from "@/types";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

function statusClass(status: PhaseEntry["status"]): string {
  switch (status) {
    case "shipped":
      return "text-emerald-300 border-emerald-700/40 bg-emerald-900/20";
    case "scaffold":
      return "text-sky-300 border-sky-700/40 bg-sky-900/20";
    default:
      return "text-slate-400 border-slate-600/40 bg-slate-800/60";
  }
}

export default function PhaseRoadmapCard() {
  const [catalog, setCatalog] = useState<PhaseCatalog | null>(null);
  const [filter, setFilter] = useState<"all" | PhaseEntry["status"]>("all");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getPhaseCatalog()
      .then(setCatalog)
      .catch((e) => setError(e instanceof Error ? e.message : "Failed to load phases"));
  }, []);

  const phases =
    catalog?.phases.filter((p) => filter === "all" || p.status === filter) ?? [];

  return (
    <div className={`${CARD_SURFACE_CLASS} space-y-4`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="overview-section-header mb-0">
          <p className="section-label">Roadmap</p>
          <h3 className="section-title flex items-center gap-2 !mt-0 !text-sm">
            <Map className="h-4 w-4 text-primary-400" />
            Roadmap phases 16–65
          </h3>
        </div>
        {catalog && (
          <div className="flex gap-2 text-xs text-slate-400">
            <span>{catalog.shipped} shipped</span>
            <span>{catalog.scaffold} scaffold</span>
            <span>{catalog.planned} planned</span>
          </div>
        )}
      </div>

      <div className="flex flex-wrap gap-2 text-xs">
        {(["all", "shipped", "scaffold", "planned"] as const).map((f) => (
          <button
            key={f}
            type="button"
            onClick={() => setFilter(f)}
            className={`px-2 py-1 rounded border ${
              filter === f
                ? "border-primary-500 text-white bg-primary-600/30"
                : "border-primary-700/30 text-slate-400"
            }`}
          >
            {f}
          </button>
        ))}
      </div>

      {error && (
        <p className="text-xs text-red-300 bg-red-500/10 border border-red-500/30 rounded px-2 py-1">
          {error}
        </p>
      )}

      {!catalog && !error && (
        <p className="text-sm text-slate-400 animate-pulse">Loading phase catalog…</p>
      )}

      <div className="max-h-[28rem] overflow-auto space-y-2">
        {phases.map((p) => (
          <div
            key={p.id}
            className="flex flex-wrap items-start gap-2 text-xs card-surface px-3 py-2"
          >
            <span className="text-slate-500 font-mono w-8 shrink-0">#{p.id}</span>
            <div className="flex-1 min-w-[12rem]">
              <p className="text-white font-medium">{p.name}</p>
              <p className="text-slate-500 mt-0.5">{p.summary}</p>
              {p.apiPath && (
                <p className="text-slate-600 font-mono mt-1">{p.apiPath}</p>
              )}
            </div>
            <span className={`px-2 py-0.5 rounded border capitalize ${statusClass(p.status)}`}>
              {p.status}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
