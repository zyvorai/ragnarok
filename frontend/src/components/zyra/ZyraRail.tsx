// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { ChevronRight, Sparkles } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";
import ZyraAgentSelector from "./ZyraAgentSelector";
import ZyraContextChips from "./ZyraContextChips";
import ZyraPanel from "./ZyraPanel";
import ZyraActionQueue from "./ZyraActionQueue";

export default function ZyraRail() {
  const { zyraRailOpen, setZyraRailOpen, pendingActionsCount } = useShellUi();

  if (!zyraRailOpen) {
    return (
      <button
        type="button"
        className="zyra-rail-toggle-collapsed"
        onClick={() => setZyraRailOpen(true)}
        aria-label="Open Zyra"
        title="Open Zyra"
      >
        <Sparkles className="h-5 w-5" />
        {pendingActionsCount > 0 && (
          <span className="zyra-rail-badge">{pendingActionsCount}</span>
        )}
      </button>
    );
  }

  return (
    <aside className="zyra-rail" aria-label="Zyra assistant">
      <div className="zyra-rail-header">
        <div className="flex items-center gap-2 min-w-0">
          <Sparkles className="h-5 w-5 text-primary-400 shrink-0" />
          <div className="min-w-0">
            <h2 className="font-semibold text-white text-sm">Zyra</h2>
            <ZyraContextChips />
          </div>
        </div>
        <button
          type="button"
          onClick={() => setZyraRailOpen(false)}
          className="btn-secondary !px-1.5 !py-1 shrink-0"
          aria-label="Collapse Zyra"
        >
          <ChevronRight className="h-4 w-4" />
        </button>
      </div>

      <div className="zyra-rail-agent-row">
        <ZyraAgentSelector />
      </div>

      <div className="zyra-rail-body">
        <ZyraPanel compact />
      </div>

      <div className="zyra-rail-actions">
        <div className="flex items-center justify-between mb-2">
          <span className="text-xs font-medium text-slate-400 uppercase tracking-wider">
            Action queue
          </span>
          {pendingActionsCount > 0 && (
            <span className="text-xs bg-warning/20 text-warning px-1.5 py-0.5 rounded">
              {pendingActionsCount}
            </span>
          )}
        </div>
        <ZyraActionQueue />
      </div>
    </aside>
  );
}
