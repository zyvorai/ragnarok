// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Play, Square, RefreshCw, Trash2 } from "lucide-react";

interface BulkActionBarProps {
  selectedCount: number;
  selectedIds: string[];
  onAction: (action: string) => void;
  onClear: () => void;
  loading: boolean;
  canDelete?: boolean;
  canWrite?: boolean;
}

export default function BulkActionBar({
  selectedCount,
  selectedIds,
  onAction,
  onClear,
  loading,
  canDelete = true,
  canWrite = true,
}: BulkActionBarProps) {
  // selectedIds available for future use (e.g., passing to onAction)
  void selectedIds;

  return (
    <div className="fixed bottom-6 left-1/2 -translate-x-1/2 z-50 flex items-center gap-3 px-5 py-3 card-surface rounded-xl shadow-2xl shadow-black/50">
      <span className="text-sm text-white font-medium">{selectedCount} selected</span>
      <div className="h-5 w-px bg-primary-700/30" />
      {canWrite ? (
        <>
          <button
            onClick={() => onAction("start")}
            disabled={loading}
            className="quick-link-chip inline-flex items-center gap-1.5 disabled:opacity-50 disabled:pointer-events-none text-success"
          >
            <Play className="h-3.5 w-3.5" />
            Start
          </button>
          <button
            onClick={() => onAction("stop")}
            disabled={loading}
            className="quick-link-chip inline-flex items-center gap-1.5 disabled:opacity-50 disabled:pointer-events-none text-warning"
          >
            <Square className="h-3.5 w-3.5" />
            Stop
          </button>
          <button
            onClick={() => onAction("restart")}
            disabled={loading}
            className="quick-link-chip inline-flex items-center gap-1.5 disabled:opacity-50 disabled:pointer-events-none text-info"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Restart
          </button>
        </>
      ) : null}
      {canDelete ? (
        <button
          onClick={() => onAction("delete")}
          disabled={loading}
          className="quick-link-chip inline-flex items-center gap-1.5 disabled:opacity-50 disabled:pointer-events-none text-danger"
        >
          <Trash2 className="h-3.5 w-3.5" />
          Delete
        </button>
      ) : null}
      <div className="h-5 w-px bg-primary-700/30" />
      <button
        onClick={onClear}
        className="quick-link-chip text-xs text-slate-500 hover:text-slate-300"
      >
        Clear
      </button>
    </div>
  );
}
