// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { AlertTriangle, AlertCircle, Info } from "lucide-react";
import type { StateIntelligence } from "@/types";

interface StateReasonBadgeProps {
  stateIntelligence?: StateIntelligence;
  compact?: boolean;
}

const severityConfig = {
  critical: {
    icon: AlertTriangle,
    bg: "bg-danger/10",
    border: "border-danger/30",
    text: "text-danger",
    dot: "bg-danger",
  },
  warning: {
    icon: AlertCircle,
    bg: "bg-warning/10",
    border: "border-warning/30",
    text: "text-warning",
    dot: "bg-warning",
  },
  info: {
    icon: Info,
    bg: "bg-slate-500/10",
    border: "border-slate-500/30",
    text: "text-slate-400",
    dot: "bg-slate-400",
  },
};

export default function StateReasonBadge({ stateIntelligence, compact }: StateReasonBadgeProps) {
  if (!stateIntelligence) return null;

  const config = severityConfig[stateIntelligence.severity] || severityConfig.info;
  const Icon = config.icon;

  if (compact) {
    return (
      <span
        className={`inline-flex items-center gap-1 px-2 py-0.5 rounded text-xs ${config.bg} ${config.border} border ${config.text}`}
        title={stateIntelligence.reason}
      >
        <Icon className="h-3 w-3 shrink-0" />
        <span className="truncate max-w-[200px]">{stateIntelligence.reason}</span>
      </span>
    );
  }

  return (
    <div className={`bg-surface-100 rounded-lg border border-primary-700/20 p-4`}>
      <div className="flex items-start gap-2 mb-2">
        <Icon className={`h-4 w-4 mt-0.5 shrink-0 ${config.text}`} />
        <div>
          <p className={`text-sm font-medium ${config.text}`}>{stateIntelligence.reason}</p>
          <p className="text-xs text-slate-500 mt-0.5">
            Code: {stateIntelligence.reason_code}
            {stateIntelligence.last_transition && (
              <span className="ml-2">
                Last transition: {new Date(stateIntelligence.last_transition).toLocaleString()}
              </span>
            )}
          </p>
        </div>
      </div>
      {stateIntelligence.contributing_factors.length > 0 && (
        <div className="mt-3 space-y-1.5 pl-6">
          {stateIntelligence.contributing_factors.map((factor, i) => (
            <div key={i} className="flex items-start gap-2 text-xs">
              <span className={`h-1.5 w-1.5 rounded-full mt-1.5 shrink-0 ${config.dot}`} />
              <div>
                <span className="text-primary-400/70 uppercase font-mono mr-1.5">{factor.source}</span>
                <span className="text-slate-400">{factor.message}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
