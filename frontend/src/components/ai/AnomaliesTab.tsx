// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle } from "lucide-react";
import type { Anomaly } from "@/types";

interface AnomaliesTabProps {
  anomalies: Anomaly[];
  onAutoHeal: (vmName: string) => void;
  canRunAi?: boolean;
}

export default function AnomaliesTab({
  anomalies,
  onAutoHeal,
  canRunAi = true,
}: AnomaliesTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">
        AI Anomaly Detection
      </h2>
      <p className="text-slate-400 mb-6">
        Proactive detection of issues before they cause problems.
      </p>

      {anomalies.length === 0 ? (
        <div className="text-center py-12">
          <CheckCircle className="h-16 w-16 text-success mx-auto mb-4" />
          <p className="text-lg font-medium text-white mb-2">
            All Systems Healthy
          </p>
          <p className="text-slate-400">
            No anomalies detected in your infrastructure
          </p>
        </div>
      ) : (
        <div className="space-y-4">
          {anomalies.map((anomaly) => (
            <div
              key={`${anomaly.vm_name}-${anomaly.anomaly_type}`}
              className={`border rounded-lg p-6 ${
                anomaly.severity === "critical"
                  ? "border-danger/50 bg-danger/10"
                  : anomaly.severity === "warning"
                    ? "border-warning/50 bg-warning/10"
                    : "border-info/50 bg-info/10"
              }`}
            >
              <div className="flex items-start justify-between mb-3">
                <div>
                  <h3 className="font-bold text-lg text-white">{anomaly.vm_name}</h3>
                  <p className="text-sm text-slate-400">
                    {anomaly.anomaly_type.replace(/_/g, " ")}
                  </p>
                </div>
                <div className="text-right">
                  <span
                    className={`px-3 py-1 rounded-full text-sm font-medium ${
                      anomaly.severity === "critical"
                        ? "bg-danger text-white"
                        : anomaly.severity === "warning"
                          ? "bg-warning text-white"
                          : "bg-info text-white"
                    }`}
                  >
                    {anomaly.severity}
                  </span>
                  <p className="text-xs text-slate-400 mt-1">
                    {anomaly.confidence.toFixed(0)}% confidence
                  </p>
                </div>
              </div>

              <p className="text-slate-300 mb-3">{anomaly.description}</p>

              <div className="bg-surface-50 rounded p-3">
                <p className="text-sm font-medium text-slate-300 mb-1">
                  Recommended Action:
                </p>
                <p className="text-white">{anomaly.recommended_action}</p>
              </div>

              {canRunAi ? (
                <div className="mt-4">
                  <button
                    onClick={() => onAutoHeal(anomaly.vm_name)}
                    className="px-4 py-2 bg-primary-500 text-white rounded hover:bg-primary-600 text-sm"
                  >
                    Auto-Heal Now
                  </button>
                </div>
              ) : null}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
