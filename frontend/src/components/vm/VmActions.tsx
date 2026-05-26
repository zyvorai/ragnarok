// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import {
  Play,
  Square,
  Pause,
  RotateCcw,
  Trash2,
  Camera,
  Copy,
  ArrowRightLeft,
  Zap,
} from "lucide-react";
import type { VirtualMachine } from "@/types";

interface VmActionsProps {
  vm: VirtualMachine;
  actionLoading: boolean;
  canWrite?: boolean;
  canDelete?: boolean;
  canMigrate?: boolean;
  onAction: (action: () => Promise<void>, successMsg: string, errorMsg: string) => void;
  onStart: () => Promise<void>;
  onStop: () => Promise<void>;
  onForceStop: () => Promise<void>;
  onPause: () => Promise<void>;
  onResume: () => Promise<void>;
  onRestart: () => Promise<void>;
  onMigrate: () => Promise<void>;
  onSnapshot: () => void;
  onClone: () => void;
  onDelete: () => void;
}

export default function VmActions({
  vm,
  actionLoading,
  canWrite = true,
  canDelete = true,
  canMigrate = true,
  onAction,
  onStart,
  onStop,
  onForceStop,
  onPause,
  onResume,
  onRestart,
  onMigrate,
  onSnapshot,
  onClone,
  onDelete,
}: VmActionsProps) {
  const isRunning = vm.status === "running";
  const isPaused = vm.status === "paused";
  const isStopped = vm.status === "stopped";

  const handleDelete = () => {
    if (!confirm(`Delete VM ${vm.name}? This cannot be undone.`)) return;
    onDelete();
  };

  if (!canWrite && !canDelete) {
    return (
      <p className="text-sm text-slate-500" title="Requires vm_write or vm_delete">
        Lifecycle actions require vm_write permission.
      </p>
    );
  }

  return (
    <div className="flex flex-wrap gap-2">
      {canWrite && isStopped && (
        <button
          onClick={() => onAction(onStart, `${vm.name} is starting`, `Failed to start ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Start
        </button>
      )}
      {canWrite && isRunning && (
        <>
          <button
            onClick={() => onAction(onStop, `${vm.name} is stopping`, `Failed to stop ${vm.name}`)}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
          >
            <Square className="h-4 w-4" />
            Stop
          </button>
          <button
            onClick={() =>
              onAction(onForceStop, `${vm.name} force stopped`, `Failed to force stop ${vm.name}`)
            }
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-danger/80 text-white rounded-lg hover:bg-danger disabled:opacity-50 transition-colors"
            title="Force stop (requires vm_write)"
          >
            <Zap className="h-4 w-4" />
            Force Stop
          </button>
        </>
      )}
      {canWrite && isRunning && !isPaused && (
        <button
          onClick={() => onAction(onPause, `${vm.name} paused`, `Failed to pause ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 transition-colors"
        >
          <Pause className="h-4 w-4" />
          Pause
        </button>
      )}
      {canWrite && isPaused && (
        <button
          onClick={() => onAction(onResume, `${vm.name} resumed`, `Failed to resume ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Resume
        </button>
      )}
      {canWrite && (
        <button
          onClick={() => onAction(onRestart, `${vm.name} is restarting`, `Failed to restart ${vm.name}`)}
          disabled={actionLoading || (!isRunning && !isPaused)}
          className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
          title="Requires vm_write"
        >
          <RotateCcw className="h-4 w-4" />
          Restart
        </button>
      )}
      {canWrite && canMigrate && isRunning && (
        <button
          onClick={() => onAction(onMigrate, "Migration initiated", "Failed to migrate VM")}
          disabled={actionLoading}
          className="flex items-center gap-1.5 px-3 py-1.5 bg-info/10 text-info text-sm rounded-md hover:bg-info/20 transition-colors disabled:opacity-50"
          title="Requires vm_migrate"
        >
          <ArrowRightLeft className="h-3.5 w-3.5" />
          Migrate
        </button>
      )}
      {canWrite && (
        <>
          <button
            onClick={onSnapshot}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
            title="Requires vm_write"
          >
            <Camera className="h-4 w-4" />
            Snapshot
          </button>
          <button
            onClick={onClone}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
            title="Requires vm_write"
          >
            <Copy className="h-4 w-4" />
            Clone
          </button>
        </>
      )}
      {canDelete && (
        <button
          onClick={handleDelete}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-danger text-white rounded-lg hover:bg-red-700 disabled:opacity-50 transition-colors"
          title="Requires vm_delete"
        >
          <Trash2 className="h-4 w-4" />
          Delete
        </button>
      )}
    </div>
  );
}
