// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useEffect, useState } from "react";
import { SlidersHorizontal } from "lucide-react";
import { getSelfTuningStatus } from "@/services/api";
import type { ExplainableRecommendation, SelfTuningStatus } from "@/types";
import ExplainableCard from "@/components/intelligence/ExplainableCard";

export default function SelfTuningCard() {
  const [status, setStatus] = useState<SelfTuningStatus | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    getSelfTuningStatus()
      .then(setStatus)
      .catch(() => setStatus(null))
      .finally(() => setLoading(false));
  }, []);

  return (
    <div className="rounded-lg border border-amber-500/20 bg-amber-500/5 p-4">
      <h2 className="text-lg font-semibold text-amber-100 flex items-center gap-2 mb-1">
        <SlidersHorizontal className="h-5 w-5 text-amber-400" />
        Self-tuning
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Advisory signals from metrics, pools, and fabric health — mode{" "}
        <code className="text-xs text-slate-400">{status?.mode ?? "suggest"}</code>
      </p>
      {loading && <p className="text-sm text-slate-500 animate-pulse">Evaluating…</p>}
      {!loading && status && status.activeSignals.length > 0 && (
        <ul className="space-y-1 mb-4 text-xs">
          {status.activeSignals.map((s) => (
            <li
              key={s.id}
              className={`px-2 py-1 rounded border ${
                s.severity === "high"
                  ? "border-red-500/30 text-red-200 bg-red-500/10"
                  : "border-amber-500/25 text-amber-100 bg-amber-500/5"
              }`}
            >
              {s.summary}
            </li>
          ))}
        </ul>
      )}
      {!loading && status && status.activeSignals.length === 0 && (
        <p className="text-sm text-emerald-400/90 mb-3">No active tuning signals.</p>
      )}
      {status?.recommendations.map((rec: ExplainableRecommendation, i) => (
        <ExplainableCard key={i} rec={rec} />
      ))}
    </div>
  );
}
