// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Activity } from "lucide-react";
import type { PlatformSummary } from "@/types";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

interface Props {
  summary: PlatformSummary | null;
  loading?: boolean;
}

function phaseColor(phase: string): string {
  switch (phase) {
    case "Operational":
      return "text-emerald-300 border-emerald-500/30 bg-emerald-500/10";
    case "Degraded":
      return "text-amber-300 border-amber-500/30 bg-amber-500/10";
    default:
      return "text-slate-300 border-slate-500/30 bg-slate-500/10";
  }
}

export default function PlatformSummaryCard({ summary, loading }: Props) {
  if (loading && !summary) {
    return (
      <div className={CARD_SURFACE_CLASS}>
        <p className="text-sm text-slate-400 animate-pulse">Loading platform summary…</p>
      </div>
    );
  }
  if (!summary) return null;

  return (
    <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
      <div className="flex items-center justify-between gap-2">
        <div className="overview-section-header mb-0 min-w-0">
          <p className="section-label">Confidential</p>
          <h3 className="section-title flex items-center gap-2 !mt-0 !text-sm">
            <Activity className="h-4 w-4 text-sky-400" />
            Platform summary
          </h3>
        </div>
        <span
          className={`text-xs px-2 py-0.5 rounded border ${phaseColor(summary.phase)}`}
        >
          {summary.phase}
        </span>
      </div>

      <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
        <div>
          <p className="text-slate-500">Pools ready</p>
          <p className="text-white font-medium">
            {summary.poolsReady}/{summary.poolsTotal}
          </p>
        </div>
        <div>
          <p className="text-slate-500">Trust domains</p>
          <p className="text-white font-medium">{summary.trustDomains}</p>
        </div>
        <div>
          <p className="text-slate-500">Audit events</p>
          <p className="text-white font-medium">{summary.auditEvents}</p>
        </div>
        <div>
          <p className="text-slate-500">Fabric</p>
          <p className="text-white font-medium">{summary.fabricStatus}</p>
        </div>
      </div>

      <div className="flex flex-wrap gap-2 text-xs">
        <span
          className={`px-2 py-1 rounded border ${
            summary.spireReady
              ? "border-emerald-700/30 text-emerald-300 bg-emerald-900/20"
              : "border-slate-600/30 text-slate-400 bg-slate-800/60"
          }`}
        >
          SPIRE {summary.spireReady ? "ready" : "not ready"}
        </span>
        {summary.sovereignActive && (
          <span className="px-2 py-1 rounded border border-violet-700/30 text-violet-300 bg-violet-900/20">
            Sovereign active
          </span>
        )}
        {summary.compositeLinked && (
          <span className="px-2 py-1 rounded border border-sky-700/30 text-sky-300 bg-sky-900/20">
            Aether linked
          </span>
        )}
      </div>

      {(summary.notes ?? []).length > 0 && (
        <ul className="text-xs text-slate-400 space-y-1 list-disc list-inside">
          {(summary.notes ?? []).map((n) => (
            <li key={n}>{n}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
