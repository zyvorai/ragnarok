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

  const handleDelete = () => {
    onDelete();
  };

  return (
    <div className="flex items-center gap-2">
      {!isRunning && !isPaused && (
        <button
          onClick={() => onAction(onStart, `${vm.name} is starting`, `Failed to start ${vm.name}`)}
          disabled={actionLoading || vm.status === 'starting'}
          className="flex items-center gap-2 px-4 py-2 bg-success text-white rounded-lg hover:bg-green-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Start
        </button>
      )}
      {(isRunning || isPaused) && (
        <>
          <button
            onClick={() => onAction(onStop, `${vm.name} is stopping`, `Failed to stop ${vm.name}`)}
            disabled={actionLoading || vm.status === 'stopping'}
            className="flex items-center gap-2 px-4 py-2 bg-warning text-white rounded-lg hover:bg-yellow-700 disabled:opacity-50 transition-colors"
          >
            <Square className="h-4 w-4" />
            Stop
          </button>
          <button
            onClick={() => onAction(onForceStop, `${vm.name} force stopped`, `Failed to force stop ${vm.name}`)}
            disabled={actionLoading || vm.status === 'stopping'}
            className="flex items-center gap-2 px-4 py-2 bg-danger/80 text-white rounded-lg hover:bg-red-700 disabled:opacity-50 transition-colors"
            title="Immediately terminate the VM without graceful shutdown"
          >
            <Zap className="h-4 w-4" />
            Force Stop
          </button>
        </>
      )}
      {isRunning && !isPaused && (
        <button
          onClick={() => onAction(onPause, `${vm.name} paused`, `Failed to pause ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 transition-colors"
        >
          <Pause className="h-4 w-4" />
          Pause
        </button>
      )}
      {isPaused && (
        <button
          onClick={() => onAction(onResume, `${vm.name} resumed`, `Failed to resume ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Resume
        </button>
      )}
      <button
        onClick={() => onAction(onRestart, `${vm.name} is restarting`, `Failed to restart ${vm.name}`)}
        disabled={actionLoading || (!isRunning && !isPaused)}
        className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
      >
        <RotateCcw className="h-4 w-4" />
        Restart
      </button>
      {isRunning && (
        <button
          onClick={() => onAction(onMigrate, "Migration initiated", "Failed to migrate VM")}
          disabled={actionLoading}
          className="flex items-center gap-1.5 px-3 py-1.5 bg-info/10 text-info text-sm rounded-md hover:bg-info/20 transition-colors disabled:opacity-50"
        >
          <ArrowRightLeft className="h-3.5 w-3.5" />
          Migrate
        </button>
      )}
      <button
        onClick={onSnapshot}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
      >
        <Camera className="h-4 w-4" />
        Snapshot
      </button>
      <button
        onClick={onClone}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 transition-colors"
      >
        <Copy className="h-4 w-4" />
        Clone
      </button>
      <button
        onClick={handleDelete}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-danger text-white rounded-lg hover:bg-red-700 disabled:opacity-50 transition-colors"
      >
        <Trash2 className="h-4 w-4" />
        Delete
      </button>
    </div>
  );
}
