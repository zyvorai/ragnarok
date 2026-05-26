// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { ChevronDown, ChevronUp, Shield } from "lucide-react";
import { useState } from "react";
import type { ExplainableRecommendation } from "@/types";

const ROLLBACK_COLORS: Record<string, string> = {
  safe: "bg-success/20 text-success",
  low_risk: "bg-info/20 text-info",
  medium_risk: "bg-warning/20 text-warning",
  high_risk: "bg-danger/20 text-danger",
  irreversible: "bg-danger/30 text-danger",
};

const LABEL_COLORS: Record<string, string> = {
  learned: "bg-violet-500/20 text-violet-300",
  correlated: "bg-primary-500/20 text-primary-300",
  heuristic: "bg-slate-500/20 text-slate-300",
  llm_assisted: "bg-amber-500/20 text-amber-300",
};

interface ExplainableCardProps {
  rec: ExplainableRecommendation;
  compact?: boolean;
}

export default function ExplainableCard({ rec, compact }: ExplainableCardProps) {
  const [open, setOpen] = useState(!compact);
  const rollbackClass =
    ROLLBACK_COLORS[rec.rollback_safety] ?? "bg-slate-500/20 text-slate-400";
  const labelClass = rec.label
    ? (LABEL_COLORS[rec.label] ?? LABEL_COLORS.heuristic)
    : LABEL_COLORS.heuristic;

  return (
    <div className="rounded-lg border border-primary-700/20 bg-surface-100 p-3">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="text-sm font-medium text-white">{rec.title}</h4>
            <span className="text-xs px-1.5 py-0.5 rounded bg-primary-500/20 text-primary-300">
              {(rec.confidence * 100).toFixed(0)}%
            </span>
            {rec.label && (
              <span className={`text-[10px] px-1.5 py-0.5 rounded uppercase ${labelClass}`}>
                {rec.label.replace("_", " ")}
              </span>
            )}
            <span className={`text-[10px] px-1.5 py-0.5 rounded flex items-center gap-0.5 ${rollbackClass}`}>
              <Shield className="h-3 w-3" />
              {rec.rollback_safety.replace("_", " ")}
            </span>
          </div>
          <p className="text-xs text-slate-400 mt-1">{rec.why}</p>
        </div>
        <button
          type="button"
          onClick={() => setOpen(!open)}
          className="text-slate-500 hover:text-slate-300 shrink-0"
          aria-label={open ? "Collapse" : "Expand"}
        >
          {open ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
        </button>
      </div>
      {open && (
        <div className="mt-3 space-y-2 border-t border-primary-700/10 pt-2">
          <p className="text-xs text-slate-500">
            <span className="text-slate-400">Impact:</span> {rec.impact}
          </p>
          {rec.evidence.length > 0 && (
            <details className="text-xs">
              <summary className="text-slate-400 cursor-pointer">Evidence ({rec.evidence.length})</summary>
              <ul className="mt-1 space-y-1 pl-2">
                {rec.evidence.map((e, i) => (
                  <li key={i} className="text-slate-500">
                    <span className="text-slate-400">{e.label}</span> ({e.kind})
                  </li>
                ))}
              </ul>
            </details>
          )}
          {rec.actions.length > 0 && (
            <ul className="text-xs text-primary-300 space-y-0.5">
              {rec.actions.map((a, i) => (
                <li key={i}>→ {a.description}</li>
              ))}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}
