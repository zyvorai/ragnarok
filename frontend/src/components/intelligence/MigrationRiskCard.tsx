// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { AlertTriangle, ArrowRightLeft } from "lucide-react";
import { getMigrationRisk } from "@/services/api";
import type { MigrationRiskAssessment } from "@/types";
import ExplainableCard from "./ExplainableCard";

interface MigrationRiskCardProps {
  vmId: string;
}

const RISK_COLORS: Record<string, string> = {
  low: "text-success",
  medium: "text-warning",
  high: "text-danger",
  critical: "text-danger",
};

export default function MigrationRiskCard({ vmId }: MigrationRiskCardProps) {
  const [risk, setRisk] = useState<MigrationRiskAssessment | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const r = await getMigrationRisk(vmId);
        if (!cancelled) setRisk(r);
      } catch {
        if (!cancelled) setRisk(null);
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [vmId]);

  if (loading) {
    return (
      <div className="text-xs text-slate-500 py-2">Assessing migration risk…</div>
    );
  }
  if (!risk) return null;

  return (
    <div className="rounded-lg border border-primary-700/20 bg-surface-100 p-4 mb-4">
      <div className="flex items-center gap-2 mb-3">
        <ArrowRightLeft className="h-4 w-4 text-primary-400" />
        <h3 className="text-sm font-medium text-white">Migration intelligence</h3>
        <span className={`text-xs font-semibold uppercase ${RISK_COLORS[risk.risk_level] ?? ""}`}>
          {risk.risk_level} risk
        </span>
      </div>
      <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs mb-3">
        <div>
          <div className="text-slate-500">Downtime</div>
          <div className="text-white font-medium">{risk.predicted_downtime_sec.toFixed(1)}s</div>
        </div>
        <div>
          <div className="text-slate-500">Bandwidth</div>
          <div className="text-white font-medium">
            {(risk.bandwidth_required_bps / 1_000_000).toFixed(0)} Mbps
          </div>
        </div>
        <div>
          <div className="text-slate-500">Rollback</div>
          <div className="text-white font-medium">{(risk.rollback_confidence * 100).toFixed(0)}%</div>
        </div>
        <div className="flex items-center gap-1 text-slate-400">
          <AlertTriangle className="h-3.5 w-3.5" />
          Pre-migrate advisory
        </div>
      </div>
      <div className="space-y-2">
        {risk.recommendations.slice(0, 2).map((rec, i) => (
          <ExplainableCard key={i} rec={rec} compact />
        ))}
      </div>
      {risk.evidence.some((e) => e.kind === "confidential") && (
        <div className="mt-3 pt-3 border-t border-primary-700/15">
          <p className="text-xs text-amber-300/90 mb-1">Confidential migration signals</p>
          <ul className="text-xs text-slate-400 space-y-1">
            {risk.evidence
              .filter((e) => e.kind === "confidential")
              .map((e) => (
                <li key={e.label}>
                  {e.label}
                </li>
              ))}
          </ul>
        </div>
      )}
    </div>
  );
}
