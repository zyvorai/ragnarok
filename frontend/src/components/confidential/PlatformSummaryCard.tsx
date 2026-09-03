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

function phaseStyle(phase: string): { color: string; borderColor: string; background: string } {
  const tone =
    phase === "Operational"
      ? "var(--ed-success)"
      : phase === "Degraded"
        ? "var(--ed-warning)"
        : "var(--ed-ink-tertiary)";
  return {
    color: tone,
    borderColor: `color-mix(in srgb, ${tone} 30%, transparent)`,
    background: `color-mix(in srgb, ${tone} 10%, transparent)`,
  };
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
            <Activity className="h-4 w-4 text-[var(--ed-info)]" />
            Platform summary
          </h3>
        </div>
        <span className="text-xs px-2 py-0.5 rounded border" style={phaseStyle(summary.phase)}>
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
          className="px-2 py-1 rounded border"
          style={
            summary.spireReady
              ? {
                  borderColor: "color-mix(in srgb, var(--ed-success) 30%, transparent)",
                  color: "var(--ed-success)",
                  background: "color-mix(in srgb, var(--ed-success) 12%, transparent)",
                }
              : { borderColor: "var(--ed-border)", color: "var(--ed-ink-tertiary)" }
          }
        >
          SPIRE {summary.spireReady ? "ready" : "not ready"}
        </span>
        {summary.sovereignActive && (
          <span
            className="px-2 py-1 rounded text-[var(--ed-violet)]"
            style={{ border: "1px solid color-mix(in srgb, var(--ed-violet) 30%, transparent)", background: "color-mix(in srgb, var(--ed-violet) 12%, transparent)" }}
          >
            Sovereign active
          </span>
        )}
        {summary.compositeLinked && (
          <span
            className="px-2 py-1 rounded text-[var(--ed-info)]"
            style={{ border: "1px solid color-mix(in srgb, var(--ed-info) 30%, transparent)", background: "color-mix(in srgb, var(--ed-info) 12%, transparent)" }}
          >
            Axiom linked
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
