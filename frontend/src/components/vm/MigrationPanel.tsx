// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useRef, useState } from "react";
import {
  ArrowRightLeft,
  X,
  Server,
  CheckCircle,
  XCircle,
} from "lucide-react";
import { usePolling } from "@/hooks/usePolling";
import {
  getMigrations,
  getMigration,
  cancelMigration,
  migrationResourceId,
} from "@/services/api";
import { formatBytes } from "@/utils/format";
import type { MigrationDetail } from "@/types";

interface MigrationPanelProps {
  vmId: string;
  vmName: string;
  vmNamespace: string;
  onMigrationComplete?: () => void;
}

const MIGRATION_PHASES = ["Pending", "Scheduling", "TargetReady", "Running", "Succeeded"];

function formatEta(seconds: number): string {
  if (seconds < 60) return `${Math.ceil(seconds)}s`;
  const mins = Math.floor(seconds / 60);
  const secs = Math.ceil(seconds % 60);
  return `${mins}m ${secs}s`;
}

export default function MigrationPanel({
  vmId,
  vmName,
  vmNamespace,
  onMigrationComplete,
}: MigrationPanelProps) {
  const onCompleteRef = useRef(onMigrationComplete);
  onCompleteRef.current = onMigrationComplete;
  void vmId;

  const matchesVm = useCallback(
    (m: { vmi_name: string; namespace: string }) =>
      m.vmi_name === vmName && m.namespace === vmNamespace,
    [vmName, vmNamespace],
  );

  const [migration, setMigration] = useState<MigrationDetail | null>(null);
  const [cancelling, setCancelling] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const isActive = migration != null && !migration.completed && !migration.failed;

  const fetchMigration = useCallback(async () => {
    try {
      // First find the active migration for this VM
      const migrations = await getMigrations();
      const active = migrations.find(
        (m) => matchesVm(m) && !m.completed && !m.failed,
      );
      if (active) {
        const detail = await getMigration(
          migrationResourceId(active.namespace, active.name),
        );
        setMigration(detail);
        if (detail.completed || detail.failed) {
          onCompleteRef.current?.();
        }
      } else {
        setMigration((prev) => {
          if (prev && (prev.completed || prev.failed)) return prev;
          const recent = migrations.find((m) => matchesVm(m));
          return recent ? prev : null;
        });
        const recent = migrations.find((m) => matchesVm(m));
        if (recent) {
          const detail = await getMigration(
            migrationResourceId(recent.namespace, recent.name),
          );
          setMigration(detail);
        }
      }
    } catch {
      setError("Failed to fetch migration status");
    }
  }, [matchesVm]);

  useEffect(() => {
    fetchMigration();
  }, [fetchMigration]);

  usePolling(fetchMigration, 3000, isActive);

  const handleCancel = async () => {
    if (!migration) return;
    setCancelling(true);
    try {
      await cancelMigration(
        migrationResourceId(migration.namespace, migration.name),
      );
      await fetchMigration();
    } catch {
      setError("Failed to cancel migration");
    } finally {
      setCancelling(false);
    }
  };

  if (!migration) return null;

  const currentPhaseIndex = MIGRATION_PHASES.indexOf(migration.phase);

  return (
    <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 mb-4">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center gap-2">
          <ArrowRightLeft className="h-4 w-4 text-primary-400" />
          <h3 className="text-white font-medium text-sm">Live Migration</h3>
          {migration.completed && (
            <span className="flex items-center gap-1 text-success text-xs">
              <CheckCircle className="h-3.5 w-3.5" /> Succeeded
            </span>
          )}
          {migration.failed && (
            <span className="flex items-center gap-1 text-danger text-xs">
              <XCircle className="h-3.5 w-3.5" /> Failed
            </span>
          )}
        </div>
        {isActive && (
          <button
            onClick={handleCancel}
            disabled={cancelling}
            className="flex items-center gap-1 px-2 py-1 text-xs text-danger hover:bg-danger/10 rounded transition-colors disabled:opacity-50"
          >
            <X className="h-3 w-3" />
            {cancelling ? "Cancelling..." : "Cancel"}
          </button>
        )}
      </div>

      {error && (
        <p className="text-danger text-xs mb-3">{error}</p>
      )}

      {/* Phase stepper */}
      <div className="flex items-center justify-between mb-4 px-2">
        {MIGRATION_PHASES.map((phase, i) => {
          const isCompleted = i < currentPhaseIndex;
          const isCurrent = i === currentPhaseIndex;
          const isFailed = migration.failed && isCurrent;

          let circleColor = "bg-surface-200";
          if (isFailed) circleColor = "bg-danger";
          else if (isCurrent) circleColor = "bg-primary-500";
          else if (isCompleted) circleColor = "bg-success";

          return (
            <div key={phase} className="flex items-center flex-1 last:flex-none">
              <div className="flex flex-col items-center">
                <div className={`w-2 h-2 rounded-full ${circleColor}`} />
                <span
                  className={`text-[10px] mt-1 whitespace-nowrap ${
                    isCurrent
                      ? "text-primary-400 font-medium"
                      : isCompleted
                        ? "text-success"
                        : "text-slate-500"
                  }`}
                >
                  {phase}
                </span>
              </div>
              {i < MIGRATION_PHASES.length - 1 && (
                <div
                  className={`flex-1 h-px mx-1 mt-[-12px] ${
                    isCompleted ? "bg-success" : "bg-surface-200"
                  }`}
                />
              )}
            </div>
          );
        })}
      </div>

      {/* Source -> Target */}
      <div className="flex items-center justify-center gap-4 mb-4">
        <div className="flex items-center gap-2 bg-surface-50 rounded-md px-3 py-2">
          <Server className="h-3.5 w-3.5 text-info" />
          <div>
            <div className="text-[10px] text-slate-500">Source</div>
            <div className="text-xs text-white font-medium">
              {migration.source_node || "Pending"}
            </div>
          </div>
        </div>
        <div className="flex items-center">
          <div className="w-8 h-px bg-primary-500" />
          <ArrowRightLeft
            className={`h-4 w-4 text-primary-400 mx-1 ${isActive ? "animate-pulse" : ""}`}
          />
          <div className="w-8 h-px bg-primary-500" />
        </div>
        <div className="flex items-center gap-2 bg-surface-50 rounded-md px-3 py-2">
          <Server className="h-3.5 w-3.5 text-success" />
          <div>
            <div className="text-[10px] text-slate-500">Target</div>
            <div className="text-xs text-white font-medium">
              {migration.target_node || "Pending"}
            </div>
          </div>
        </div>
      </div>

      {/* Progress bar */}
      {migration.progress_percent != null && (
        <div className="mb-3">
          <div className="flex items-center justify-between text-[10px] text-slate-500 mb-1">
            <span>Progress</span>
            <span>{migration.progress_percent}%</span>
          </div>
          <div className="h-2 rounded-full bg-surface-200 overflow-hidden">
            <div
              className="h-full rounded-full bg-gradient-to-r from-primary-500 to-primary-400 transition-all duration-500"
              style={{ width: `${migration.progress_percent}%` }}
            />
          </div>
        </div>
      )}

      {/* Metrics row */}
      <div className="flex items-center gap-6 text-sm">
        {migration.bandwidth_bytes_per_sec != null && (
          <div>
            <span className="text-slate-500 text-[10px] block">Bandwidth</span>
            <span className="text-white font-mono text-xs">
              {formatBytes(migration.bandwidth_bytes_per_sec)}/s
            </span>
          </div>
        )}
        {migration.data_transferred_bytes != null && (
          <div>
            <span className="text-slate-500 text-[10px] block">Transferred</span>
            <span className="text-white font-mono text-xs">
              {formatBytes(migration.data_transferred_bytes)}
            </span>
          </div>
        )}
        {migration.estimated_eta_seconds != null && isActive && (
          <div>
            <span className="text-slate-500 text-[10px] block">ETA</span>
            <span className="text-white font-mono text-xs">
              {formatEta(migration.estimated_eta_seconds)}
            </span>
          </div>
        )}
      </div>
    </div>
  );
}
