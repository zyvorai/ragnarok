// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import {
  Clock,
  Server,
  HardDrive,
  Network,
  AlertTriangle,
  CheckCircle,
  Info,
  Activity,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getRootCause } from "@/services/api";
import type { RootCauseAnalysis } from "@/types";

interface RootCausePanelProps {
  vmId: string;
}

function ConfidenceBadge({ confidence }: { confidence: number }) {
  const pct = Math.round(confidence * 100);
  let color = "text-success bg-success/10";
  if (pct < 50) {
    color = "text-danger bg-danger/10";
  } else if (pct < 80) {
    color = "text-warning bg-warning/10";
  }
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded text-xs font-medium ${color}`}>
      {pct}% confidence
    </span>
  );
}

function PhaseBadge({ phase }: { phase: string }) {
  const lower = phase.toLowerCase();
  let color = "text-slate-400 bg-slate-500/10";
  if (lower === "running") color = "text-success bg-success/10";
  else if (lower === "pending") color = "text-warning bg-warning/10";
  else if (lower === "failed") color = "text-danger bg-danger/10";
  else if (lower === "succeeded") color = "text-info bg-info/10";
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded text-xs font-medium capitalize ${color}`}>
      {phase}
    </span>
  );
}

export default function RootCausePanel({ vmId }: RootCausePanelProps) {
  const [data, setData] = useState<RootCauseAnalysis | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    getRootCause(vmId)
      .then((result) => {
        if (!cancelled) setData(result);
      })
      .catch(() => {
        if (!cancelled) setError("Failed to load root cause analysis");
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmId]);

  if (loading) return <LoadingSpinner message="Analyzing root cause..." />;
  if (error) return <ErrorAlert message={error} />;
  if (!data) return null;

  return (
    <div className="space-y-6 animate-fade-in">
      {/* Summary Card */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
        <div className="flex items-start justify-between gap-4">
          <div className="flex items-start gap-3">
            <Activity className="h-5 w-5 text-primary-400 mt-0.5 shrink-0" />
            <div>
              <h3 className="text-white font-medium text-sm">Root Cause Analysis</h3>
              <p className="text-slate-400 text-sm mt-1">{data.summary}</p>
              {data.root_cause && (
                <div className="mt-3 p-3 bg-surface-50 rounded border border-primary-700/10">
                  <p className="text-xs text-primary-400/70 uppercase font-mono mb-1">Root Cause</p>
                  <p className="text-sm text-white">{data.root_cause}</p>
                </div>
              )}
            </div>
          </div>
          <ConfidenceBadge confidence={data.confidence} />
        </div>
      </div>

      {/* Event Timeline */}
      {data.event_chain.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-white font-medium text-sm mb-4 flex items-center gap-2">
            <Clock className="h-4 w-4 text-primary-400" />
            Event Timeline
          </h3>
          <div className="relative ml-2">
            <div className="absolute left-1.5 top-2 bottom-2 border-l-2 border-primary-700/30" />
            <div className="space-y-4">
              {data.event_chain.map((event, i) => {
                const isWarning = event.event_type.toLowerCase() === "warning";
                const dotColor = isWarning ? "bg-warning" : "bg-success";
                return (
                  <div key={i} className="relative pl-6">
                    <div className={`absolute left-0 top-1.5 h-3 w-3 rounded-full border-2 border-surface-100 ${dotColor}`} />
                    <div>
                      <div className="flex items-center gap-2 flex-wrap">
                        <span className={`text-xs font-medium ${isWarning ? "text-warning" : "text-success"}`}>
                          {event.reason}
                        </span>
                        <span className="text-[10px] text-slate-600 font-mono">{event.source}</span>
                        {event.timestamp && (
                          <span className="text-[10px] text-slate-600">
                            {new Date(event.timestamp).toLocaleString()}
                          </span>
                        )}
                      </div>
                      <p className="text-sm text-slate-400 mt-0.5">{event.message}</p>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Diagnosis Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {/* Pod Diagnosis */}
        {data.pod_diagnosis && (
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
            <h3 className="text-white font-medium text-sm mb-3 flex items-center gap-2">
              <Server className="h-4 w-4 text-primary-400" />
              Pod Diagnosis
            </h3>
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <span className="text-slate-400 text-sm">{data.pod_diagnosis.pod_name}</span>
                <PhaseBadge phase={data.pod_diagnosis.phase} />
              </div>
              {data.pod_diagnosis.restart_count > 0 && (
                <div className="flex items-center gap-2 text-xs">
                  <AlertTriangle className="h-3 w-3 text-warning" />
                  <span className="text-warning">{data.pod_diagnosis.restart_count} restarts</span>
                </div>
              )}
              {data.pod_diagnosis.container_statuses.length > 0 && (
                <div className="space-y-2">
                  <p className="text-xs text-primary-400/70 uppercase font-mono">Containers</p>
                  {data.pod_diagnosis.container_statuses.map((container, i) => (
                    <div key={i} className="p-2 bg-surface-50 rounded border border-primary-700/10">
                      <div className="flex items-center justify-between">
                        <span className="text-xs text-white font-medium">{container.name}</span>
                        <span className="text-[10px] text-slate-500 capitalize">{container.state}</span>
                      </div>
                      {container.reason && (
                        <p className="text-xs text-warning mt-1">{container.reason}</p>
                      )}
                      {container.message && (
                        <p className="text-xs text-slate-500 mt-0.5">{container.message}</p>
                      )}
                      {container.restart_count > 0 && (
                        <p className="text-xs text-slate-500 mt-0.5">{container.restart_count} restarts</p>
                      )}
                    </div>
                  ))}
                </div>
              )}
              {data.pod_diagnosis.issues.length > 0 && (
                <div className="space-y-1">
                  <p className="text-xs text-primary-400/70 uppercase font-mono">Issues</p>
                  {data.pod_diagnosis.issues.map((issue, i) => (
                    <div key={i} className="flex items-start gap-2 text-xs">
                      <AlertTriangle className="h-3 w-3 text-danger mt-0.5 shrink-0" />
                      <span className="text-slate-400">{issue}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}

        {/* Node Diagnosis */}
        {data.node_diagnosis && (
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
            <h3 className="text-white font-medium text-sm mb-3 flex items-center gap-2">
              <Network className="h-4 w-4 text-primary-400" />
              Node Diagnosis
            </h3>
            <div className="space-y-3">
              <span className="text-slate-400 text-sm">{data.node_diagnosis.node_name}</span>
              {data.node_diagnosis.conditions.length > 0 && (
                <div className="flex flex-wrap gap-1.5">
                  {data.node_diagnosis.conditions.map((cond, i) => {
                    const isReady = cond.condition_type === "Ready" && cond.status === "True";
                    const isPressure = cond.condition_type.includes("Pressure") && cond.status === "True";
                    let color = "text-slate-400 bg-slate-500/10";
                    if (isReady) color = "text-success bg-success/10";
                    else if (isPressure) color = "text-danger bg-danger/10";
                    return (
                      <span
                        key={i}
                        className={`inline-flex items-center px-2 py-0.5 rounded text-xs ${color}`}
                        title={cond.message || cond.reason || ""}
                      >
                        {cond.condition_type}: {cond.status}
                      </span>
                    );
                  })}
                </div>
              )}
              {data.node_diagnosis.issues.length > 0 && (
                <div className="space-y-1">
                  <p className="text-xs text-primary-400/70 uppercase font-mono">Issues</p>
                  {data.node_diagnosis.issues.map((issue, i) => (
                    <div key={i} className="flex items-start gap-2 text-xs">
                      <AlertTriangle className="h-3 w-3 text-danger mt-0.5 shrink-0" />
                      <span className="text-slate-400">{issue}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}

        {/* Storage Diagnosis */}
        {data.storage_diagnosis && (
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
            <h3 className="text-white font-medium text-sm mb-3 flex items-center gap-2">
              <HardDrive className="h-4 w-4 text-primary-400" />
              Storage Diagnosis
            </h3>
            <div className="space-y-3">
              {data.storage_diagnosis.volumes.length > 0 && (
                <div className="space-y-2">
                  {data.storage_diagnosis.volumes.map((vol, i) => (
                    <div key={i} className="p-2 bg-surface-50 rounded border border-primary-700/10">
                      <div className="flex items-center justify-between">
                        <span className="text-xs text-white font-medium">{vol.name}</span>
                        <PhaseBadge phase={vol.status} />
                      </div>
                      {vol.storage_class && (
                        <p className="text-[10px] text-slate-500 mt-0.5 font-mono">{vol.storage_class}</p>
                      )}
                      {vol.issue && (
                        <p className="text-xs text-warning mt-1">{vol.issue}</p>
                      )}
                    </div>
                  ))}
                </div>
              )}
              {data.storage_diagnosis.issues.length > 0 && (
                <div className="space-y-1">
                  <p className="text-xs text-primary-400/70 uppercase font-mono">Issues</p>
                  {data.storage_diagnosis.issues.map((issue, i) => (
                    <div key={i} className="flex items-start gap-2 text-xs">
                      <AlertTriangle className="h-3 w-3 text-danger mt-0.5 shrink-0" />
                      <span className="text-slate-400">{issue}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}
      </div>

      {/* Recommendations */}
      {data.recommendations.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-white font-medium text-sm mb-3 flex items-center gap-2">
            <Info className="h-4 w-4 text-primary-400" />
            Recommendations
          </h3>
          <div className="space-y-2">
            {data.recommendations.map((rec, i) => (
              <div key={i} className="flex items-start gap-2 text-sm">
                <CheckCircle className="h-4 w-4 text-success mt-0.5 shrink-0" />
                <span className="text-slate-400">{rec}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
