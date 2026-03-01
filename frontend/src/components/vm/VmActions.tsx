import {
  Play,
  Square,
  Pause,
  RotateCcw,
  Trash2,
  Camera,
  Copy,
} from "lucide-react";
import type { VirtualMachine } from "@/types";

interface VmActionsProps {
  vm: VirtualMachine;
  actionLoading: boolean;
  onAction: (action: () => Promise<void>, successMsg: string, errorMsg: string) => void;
  onStart: () => Promise<void>;
  onStop: () => Promise<void>;
  onPause: () => Promise<void>;
  onResume: () => Promise<void>;
  onRestart: () => Promise<void>;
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
  onPause,
  onResume,
  onRestart,
  onSnapshot,
  onClone,
  onDelete,
}: VmActionsProps) {
  const isRunning = vm.status === "running";
  const isPaused = vm.status === "paused";

  return (
    <div className="flex items-center gap-2">
      {!isRunning && !isPaused && (
        <button
          onClick={() => onAction(onStart, `${vm.name} is starting`, `Failed to start ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-green-600 text-white rounded-lg hover:bg-green-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Start
        </button>
      )}
      {(isRunning || isPaused) && (
        <button
          onClick={() => onAction(onStop, `${vm.name} is stopping`, `Failed to stop ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-yellow-600 text-white rounded-lg hover:bg-yellow-700 disabled:opacity-50 transition-colors"
        >
          <Square className="h-4 w-4" />
          Stop
        </button>
      )}
      {isRunning && !isPaused && (
        <button
          onClick={() => onAction(onPause, `${vm.name} paused`, `Failed to pause ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 disabled:opacity-50 transition-colors"
        >
          <Pause className="h-4 w-4" />
          Pause
        </button>
      )}
      {isPaused && (
        <button
          onClick={() => onAction(onResume, `${vm.name} resumed`, `Failed to resume ${vm.name}`)}
          disabled={actionLoading}
          className="flex items-center gap-2 px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 disabled:opacity-50 transition-colors"
        >
          <Play className="h-4 w-4" />
          Resume
        </button>
      )}
      <button
        onClick={() => onAction(onRestart, `${vm.name} is restarting`, `Failed to restart ${vm.name}`)}
        disabled={actionLoading || (!isRunning && !isPaused)}
        className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
      >
        <RotateCcw className="h-4 w-4" />
        Restart
      </button>
      <button
        onClick={onSnapshot}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
      >
        <Camera className="h-4 w-4" />
        Snapshot
      </button>
      <button
        onClick={onClone}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
      >
        <Copy className="h-4 w-4" />
        Clone
      </button>
      <button
        onClick={onDelete}
        disabled={actionLoading}
        className="flex items-center gap-2 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 disabled:opacity-50 transition-colors"
      >
        <Trash2 className="h-4 w-4" />
        Delete
      </button>
    </div>
  );
}
