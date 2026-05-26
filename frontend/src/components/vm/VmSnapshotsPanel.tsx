// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Camera, RotateCcw, RefreshCw } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import EmptyState from "@/components/ui/EmptyState";
import ConfirmDialog from "@/components/ConfirmDialog";
import { listVmSnapshots, restoreVm } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import type { VmSnapshotInfo } from "@/types";

interface VmSnapshotsPanelProps {
  vmId: string;
}

export default function VmSnapshotsPanel({ vmId }: VmSnapshotsPanelProps) {
  const addToast = useToastStore((s) => s.addToast);
  const [snaps, setSnaps] = useState<VmSnapshotInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [restoreTarget, setRestoreTarget] = useState<string | null>(null);
  const [restoring, setRestoring] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setSnaps(await listVmSnapshots(vmId));
    } catch {
      setSnaps([]);
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    load();
  }, [load]);

  const confirmRestore = async () => {
    if (!restoreTarget) return;
    setRestoring(true);
    try {
      const res = await restoreVm(vmId, restoreTarget);
      addToast(`Restore started: ${res.restore_name}`, "success");
      setRestoreTarget(null);
    } catch {
      addToast("Restore failed", "error");
    } finally {
      setRestoring(false);
    }
  };

  if (loading) return <LoadingSpinner className="py-8" />;

  return (
    <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-white flex items-center gap-2">
          <Camera className="h-5 w-5 text-primary-400" />
          Snapshots
        </h3>
        <button
          type="button"
          onClick={load}
          className="p-2 text-slate-400 hover:text-white rounded-lg hover:bg-surface-50"
          aria-label="Refresh snapshots"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {snaps.length === 0 ? (
        <EmptyState
          icon={Camera}
          title="No snapshots yet"
          description="Create a snapshot from the VM actions menu to enable point-in-time restore."
        />
      ) : (
        <div className="space-y-2">
          {snaps.map((s) => (
            <div
              key={s.name}
              className="flex flex-wrap items-center justify-between gap-2 p-3 bg-surface-50 rounded-lg"
            >
              <div>
                <p className="text-white font-medium font-mono text-sm">{s.name}</p>
                <p className="text-xs text-slate-500 mt-0.5">
                  {s.phase ?? "unknown"}
                  {s.ready_to_use ? " · ready" : ""}
                  {s.created_at ? ` · ${new Date(s.created_at).toLocaleString()}` : ""}
                </p>
              </div>
              <button
                type="button"
                disabled={!s.ready_to_use}
                onClick={() => setRestoreTarget(s.name)}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs bg-primary-500/20 text-primary-300 hover:bg-primary-500/30 rounded-lg disabled:opacity-40"
              >
                <RotateCcw className="h-3.5 w-3.5" />
                Restore
              </button>
            </div>
          ))}
        </div>
      )}

      <ConfirmDialog
        open={!!restoreTarget}
        title="Restore from snapshot"
        message={`Restore this VM from snapshot "${restoreTarget}"? The VM may restart during restore.`}
        confirmLabel={restoring ? "Restoring…" : "Restore"}
        destructive
        onConfirm={confirmRestore}
        onCancel={() => setRestoreTarget(null)}
      />
    </div>
  );
}
