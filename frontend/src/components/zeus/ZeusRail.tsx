// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { ChevronRight, Sparkles } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";
import ZeusAgentSelector from "./ZeusAgentSelector";
import ZeusContextChips from "./ZeusContextChips";
import ZeusPanel from "./ZeusPanel";
import ZeusActionQueue from "./ZeusActionQueue";

export default function ZeusRail() {
  const { zeusRailOpen, setZeusRailOpen, pendingActionsCount } = useShellUi();

  if (!zeusRailOpen) {
    return (
      <button
        type="button"
        className="zeus-rail-toggle-collapsed"
        onClick={() => setZeusRailOpen(true)}
        aria-label="Open Zeus"
        title="Open Zeus"
      >
        <Sparkles className="h-5 w-5" />
        {pendingActionsCount > 0 && (
          <span className="zeus-rail-badge">{pendingActionsCount}</span>
        )}
      </button>
    );
  }

  return (
    <aside className="zeus-rail" aria-label="Zeus assistant">
      <div className="zeus-rail-header">
        <div className="flex items-center gap-2 min-w-0">
          <Sparkles className="h-5 w-5 text-primary-400 shrink-0" />
          <div className="min-w-0">
            <h2 className="font-semibold text-white text-sm">Zeus</h2>
            <ZeusContextChips />
          </div>
        </div>
        <button
          type="button"
          onClick={() => setZeusRailOpen(false)}
          className="btn-secondary !px-1.5 !py-1 shrink-0"
          aria-label="Collapse Zeus"
        >
          <ChevronRight className="h-4 w-4" />
        </button>
      </div>

      <div className="zeus-rail-agent-row">
        <ZeusAgentSelector />
      </div>

      <div className="zeus-rail-body">
        <ZeusPanel compact />
      </div>

      <div className="zeus-rail-actions">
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
        <ZeusActionQueue />
      </div>
    </aside>
  );
}
