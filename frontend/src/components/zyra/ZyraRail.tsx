// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { X, Sparkles } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";
import ZyraAgentSelector from "./ZyraAgentSelector";
import ZyraContextChips from "./ZyraContextChips";
import ZyraPanel from "./ZyraPanel";
import ZyraActionQueue from "./ZyraActionQueue";

/** Zyra as an optional overlay drawer — never a permanent third column. */
export default function ZyraRail() {
  const { zyraRailOpen, setZyraRailOpen, pendingActionsCount } = useShellUi();

  if (!zyraRailOpen) return null;

  return (
    <div className="fixed inset-0 z-[45] flex justify-end" role="dialog" aria-label="Zyra assistant">
      <button
        type="button"
        className="absolute inset-0 bg-black/30 border-0 cursor-default"
        aria-label="Close Zyra"
        onClick={() => setZyraRailOpen(false)}
      />
      <aside className="relative z-10 flex h-full w-full max-w-md flex-col border-l border-[var(--ed-border)] bg-[var(--ed-bg-elevated)] shadow-2xl animate-slide-in">
        <div className="flex items-center justify-between gap-2 border-b border-[var(--ed-hairline)] px-4 py-3">
          <div className="flex items-center gap-2 min-w-0">
            <Sparkles className="h-5 w-5 text-[var(--ed-accent)] shrink-0" />
            <div className="min-w-0">
              <h2 className="font-semibold text-[var(--ed-ink)] text-sm">Zyra</h2>
              <ZyraContextChips />
            </div>
          </div>
          <button
            type="button"
            onClick={() => setZyraRailOpen(false)}
            className="ed-nav-icon"
            aria-label="Close Zyra"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="px-4 py-2 border-b border-[var(--ed-hairline)]">
          <ZyraAgentSelector />
        </div>

        <div className="flex-1 overflow-auto px-2 py-2">
          <ZyraPanel compact />
        </div>

        <div className="border-t border-[var(--ed-hairline)] px-4 py-3">
          <div className="flex items-center justify-between mb-2">
            <span className="text-xs font-medium text-[var(--ed-ink-secondary)]">Action queue</span>
            {pendingActionsCount > 0 && (
              <span className="text-xs bg-[color-mix(in_srgb,var(--ed-warning)_20%,transparent)] text-[var(--ed-warning)] px-1.5 py-0.5 rounded">
                {pendingActionsCount}
              </span>
            )}
          </div>
          <ZyraActionQueue />
        </div>
      </aside>
    </div>
  );
}
