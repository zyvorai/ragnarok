// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { Clock, User, GitCompare, AlertTriangle, Bookmark } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmChanges, getVmDrift, setVmBaseline } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import type { ChangeHistory, DriftReport } from "@/types";

interface ChangeHistoryPanelProps {
  vmId: string;
}

export default function ChangeHistoryPanel({ vmId }: ChangeHistoryPanelProps) {
  const [history, setHistory] = useState<ChangeHistory | null>(null);
  const [drift, setDrift] = useState<DriftReport | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [settingBaseline, setSettingBaseline] = useState(false);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);

    Promise.all([getVmChanges(vmId), getVmDrift(vmId)])
      .then(([changesResult, driftResult]) => {
        if (!cancelled) {
          setHistory(changesResult);
          setDrift(driftResult);
        }
      })
      .catch(() => {
        if (!cancelled) setError("Failed to load change history");
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [vmId]);

  const handleSetBaseline = async () => {
    setSettingBaseline(true);
    try {
      await setVmBaseline(vmId);
      addToast("Baseline set successfully", "success");
      // Refresh drift report
      const driftResult = await getVmDrift(vmId);
      setDrift(driftResult);
    } catch {
      addToast("Failed to set baseline", "error");
    } finally {
      setSettingBaseline(false);
    }
  };

  if (loading) return <LoadingSpinner message="Loading change history..." />;
  if (error) return <ErrorAlert message={error} />;

  const changes = history?.changes || [];

  return (
    <div className="space-y-4 animate-fade-in">
      {/* Header with Set Baseline button */}
      <div className="flex items-center justify-between">
        <h3 className="text-white font-medium text-sm flex items-center gap-2">
          <Clock className="h-4 w-4 text-primary-400" />
          Change History
        </h3>
        <button
          onClick={handleSetBaseline}
          disabled={settingBaseline}
          className="flex items-center gap-1.5 px-3 py-1.5 bg-surface-100 border border-primary-700/20 text-slate-300 text-xs rounded-md hover:bg-surface-200/50 hover:text-white transition-colors disabled:opacity-50"
        >
          <Bookmark className="h-3.5 w-3.5" />
          {settingBaseline ? "Setting..." : "Set Baseline"}
        </button>
      </div>

      {/* Drift Alert */}
      {drift && drift.has_drift && (
        <div className="mb-4 p-3 bg-warning/5 rounded-lg border border-warning/20">
          <div className="flex items-center gap-2 mb-2">
            <AlertTriangle className="h-4 w-4 text-warning" />
            <span className="text-sm text-warning font-medium">Configuration Drift Detected</span>
          </div>
          <div className="space-y-1">
            {drift.drifts.map((d, i) => (
              <div key={i} className="text-xs font-mono text-slate-400">
                {d.field}:{" "}
                <span className="text-danger">{d.old_value}</span>
                {" "}&rarr;{" "}
                <span className="text-success">{d.new_value}</span>
              </div>
            ))}
          </div>
          {drift.baseline_set_at && (
            <div className="mt-2 text-[10px] text-slate-600">
              Baseline set {new Date(drift.baseline_set_at).toLocaleString()} by {drift.baseline_set_by}
            </div>
          )}
        </div>
      )}

      {/* Timeline */}
      {changes.length === 0 ? (
        <div className="bg-surface-100 rounded-lg p-8 border border-primary-700/20 text-center">
          <GitCompare className="h-6 w-6 text-slate-600 mx-auto mb-2" />
          <p className="text-slate-500 text-sm">No changes recorded yet</p>
        </div>
      ) : (
        <div className="space-y-0">
          {changes.map((change, i) => (
            <div key={i} className="relative pl-8 pb-4">
              {/* Vertical line */}
              {i < changes.length - 1 && (
                <div className="absolute left-[11px] top-6 bottom-0 w-px bg-primary-700/30" />
              )}
              {/* Dot */}
              <div className="absolute left-1.5 top-1.5 w-3 h-3 rounded-full bg-primary-500 border-2 border-surface-100" />
              {/* Content */}
              <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-3">
                <div className="flex items-center justify-between mb-1">
                  <span className="text-xs text-primary-400 font-medium capitalize">{change.action}</span>
                  <span className="text-[10px] text-slate-600 font-mono">
                    {new Date(change.timestamp).toLocaleString()}
                  </span>
                </div>
                <div className="text-xs text-slate-400 flex items-center gap-1">
                  <User className="h-3 w-3" />
                  by <span className="text-slate-300">{change.changed_by}</span>
                </div>
                {/* Diff section */}
                {change.diff.length > 0 && (
                  <div className="mt-2 space-y-1">
                    {change.diff.map((d, j) => (
                      <div key={j} className="text-xs font-mono">
                        <span className="text-slate-500">{d.field}: </span>
                        {d.old_value && <span className="text-danger line-through">{d.old_value}</span>}
                        {d.old_value && d.new_value && <span className="text-slate-600"> &rarr; </span>}
                        {d.new_value && <span className="text-success">{d.new_value}</span>}
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
