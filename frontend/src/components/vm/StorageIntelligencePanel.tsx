import { useState, useEffect, useCallback } from "react";
import {
  HardDrive,
  Database,
  Camera,
  AlertTriangle,
  CheckCircle,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmStorageIntelligence } from "@/services/api";
import type { StorageIntelligence } from "@/types";

interface StorageIntelligencePanelProps {
  vmId: string;
}

function HealthBadge({ overall }: { overall: string }) {
  const lower = overall.toLowerCase();
  let color = "text-slate-400 bg-slate-500/10";
  if (lower === "healthy") color = "text-success bg-success/10";
  else if (lower === "degraded") color = "text-warning bg-warning/10";
  else if (lower === "critical") color = "text-danger bg-danger/10";
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium capitalize ${color}`}>
      {overall}
    </span>
  );
}

export default function StorageIntelligencePanel({ vmId }: StorageIntelligencePanelProps) {
  const [data, setData] = useState<StorageIntelligence | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchData = useCallback(async () => {
    try {
      setError(null);
      const result = await getVmStorageIntelligence(vmId);
      setData(result);
    } catch {
      setError("Failed to load storage intelligence");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    getVmStorageIntelligence(vmId)
      .then((result) => {
        if (!cancelled) setData(result);
      })
      .catch(() => {
        if (!cancelled) setError("Failed to load storage intelligence");
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmId, fetchData]);

  if (loading) return <LoadingSpinner message="Analyzing storage..." />;
  if (error) return <ErrorAlert message={error} />;
  if (!data) return null;

  const severityBorder = (severity: string) => {
    const lower = severity.toLowerCase();
    if (lower === "critical") return "border-l-danger";
    if (lower === "warning") return "border-l-warning";
    return "border-l-info";
  };

  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center gap-2 mb-2">
        <Database className="h-4 w-4 text-primary-400" />
        <h3 className="text-white font-medium text-sm">Storage Intelligence</h3>
      </div>

      {/* Storage Health Summary */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
        <div className="flex items-center justify-between mb-3">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider flex items-center gap-2">
            <HardDrive className="h-3.5 w-3.5 text-primary-400" />
            Storage Health
          </h3>
          <HealthBadge overall={data.storage_health.overall} />
        </div>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          <div className="p-2 bg-surface-50 rounded border border-primary-700/10 text-center">
            <div className="text-lg font-bold text-success">{data.storage_health.pvc_bound_count}</div>
            <div className="text-[10px] text-slate-600 uppercase">Bound PVCs</div>
          </div>
          <div className="p-2 bg-surface-50 rounded border border-primary-700/10 text-center">
            <div className={`text-lg font-bold ${data.storage_health.pvc_pending_count > 0 ? "text-warning" : "text-slate-400"}`}>
              {data.storage_health.pvc_pending_count}
            </div>
            <div className="text-[10px] text-slate-600 uppercase">Pending PVCs</div>
          </div>
          <div className="p-2 bg-surface-50 rounded border border-primary-700/10 text-center">
            <div className={`text-lg font-bold ${data.storage_health.pvc_lost_count > 0 ? "text-danger" : "text-slate-400"}`}>
              {data.storage_health.pvc_lost_count}
            </div>
            <div className="text-[10px] text-slate-600 uppercase">Lost PVCs</div>
          </div>
          <div className="p-2 bg-surface-50 rounded border border-primary-700/10 text-center">
            <div className="text-lg font-bold text-primary-400">{data.storage_health.total_storage_requested}</div>
            <div className="text-[10px] text-slate-600 uppercase">Total Requested</div>
          </div>
        </div>
      </div>

      {/* Volumes Detail */}
      {data.volumes.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <HardDrive className="h-3.5 w-3.5 text-primary-400" />
            Volumes
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {data.volumes.map((vol) => (
              <div key={vol.name} className="bg-surface-50 rounded-lg border border-primary-700/10 p-3">
                <div className="flex items-center justify-between">
                  <span className="text-sm text-white font-medium">{vol.name}</span>
                  <span className="text-xs px-2 py-0.5 rounded-full bg-surface-200 text-slate-400">
                    {vol.volume_type}
                  </span>
                </div>
                <div className="mt-2 grid grid-cols-3 gap-2 text-xs">
                  <div>
                    <span className="text-slate-600">Size: </span>
                    <span className="text-slate-300">{vol.size || "\u2014"}</span>
                  </div>
                  <div>
                    <span className="text-slate-600">Bus: </span>
                    <span className="text-slate-300 font-mono">{vol.bus}</span>
                  </div>
                  <div>
                    <span className="text-slate-600">Class: </span>
                    <span className="text-slate-300">{vol.storage_class || "\u2014"}</span>
                  </div>
                </div>
                {vol.phase && (
                  <div className="mt-1">
                    <span className={`text-xs px-2 py-0.5 rounded-full ${
                      vol.phase === "Bound"
                        ? "bg-success/10 text-success"
                        : vol.phase === "Pending"
                          ? "bg-warning/10 text-warning"
                          : "bg-danger/10 text-danger"
                    }`}>
                      {vol.phase}
                    </span>
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Snapshot Lineage */}
      {data.snapshot_lineage.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <Camera className="h-3.5 w-3.5 text-primary-400" />
            Snapshot Lineage
          </h3>
          <div className="space-y-0">
            {data.snapshot_lineage.map((snap, i) => (
              <div key={snap.name} className="relative pl-8 pb-3">
                {i < data.snapshot_lineage.length - 1 && (
                  <div className="absolute left-[11px] top-5 bottom-0 w-px bg-primary-700/30" />
                )}
                <div className="absolute left-1 top-1 w-4 h-4 rounded-full border-2 border-primary-500 bg-surface-100 flex items-center justify-center">
                  {snap.ready ? (
                    <div className="w-2 h-2 rounded-full bg-success" />
                  ) : (
                    <div className="w-2 h-2 rounded-full bg-warning animate-pulse" />
                  )}
                </div>
                <div className="bg-surface-50 rounded-lg border border-primary-700/10 p-2">
                  <div className="flex items-center justify-between">
                    <span className="text-xs text-white font-medium">{snap.name}</span>
                    <span className={`text-[10px] ${snap.ready ? "text-success" : "text-warning"}`}>
                      {snap.ready ? "Ready" : "In Progress"}
                    </span>
                  </div>
                  {snap.created_at && (
                    <div className="text-[10px] text-slate-600 mt-0.5">
                      {new Date(snap.created_at).toLocaleString()}
                    </div>
                  )}
                  {snap.parent && (
                    <div className="text-[10px] text-slate-600 mt-0.5">
                      Parent: <span className="font-mono">{snap.parent}</span>
                    </div>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Storage Issues */}
      {data.issues.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <AlertTriangle className="h-3.5 w-3.5 text-warning" />
            Storage Issues
          </h3>
          <div className="space-y-2">
            {data.issues.map((issue, i) => (
              <div
                key={i}
                className={`p-3 bg-surface-50 rounded border-l-4 ${severityBorder(issue.severity)}`}
              >
                <div className="flex items-center justify-between">
                  <span className="text-sm text-white font-medium">{issue.title}</span>
                  <span className={`text-[10px] uppercase font-medium ${
                    issue.severity.toLowerCase() === "critical"
                      ? "text-danger"
                      : issue.severity.toLowerCase() === "warning"
                        ? "text-warning"
                        : "text-info"
                  }`}>
                    {issue.severity}
                  </span>
                </div>
                <p className="text-xs text-slate-400 mt-1">{issue.description}</p>
                {issue.volume && (
                  <span className="text-[10px] text-slate-600 font-mono mt-1 inline-block">
                    Volume: {issue.volume}
                  </span>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Recommendations */}
      {data.recommendations.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <CheckCircle className="h-3.5 w-3.5 text-success" />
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
