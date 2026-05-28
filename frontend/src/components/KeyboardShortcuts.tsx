// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { X } from "lucide-react";

interface KeyboardShortcutsProps {
  open: boolean;
  onClose: () => void;
}

const shortcuts = [
  { keys: "?", description: "Show keyboard shortcuts" },
  { keys: "g d", description: "Go to Dashboard" },
  { keys: "g v", description: "Go to Virtual Machines" },
  { keys: "g a", description: "Go to AI Intelligence" },
  { keys: "g s", description: "Go to Settings" },
  { keys: "c", description: "Create new VM" },
  { keys: "Esc", description: "Close modal / cancel" },
];

export default function KeyboardShortcuts({ open, onClose }: KeyboardShortcutsProps) {
  useEffect(() => {
    if (!open) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", handleKey);
    return () => document.removeEventListener("keydown", handleKey);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-[70] flex items-center justify-center bg-black/60 backdrop-blur-sm p-4"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-labelledby="keyboard-shortcuts-title"
    >
      <div
        className="bg-slate-900 border border-slate-700/50 rounded-xl shadow-2xl w-full max-w-md animate-fade-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-4 py-3 border-b border-slate-700/50">
          <h3 id="keyboard-shortcuts-title" className="text-sm font-semibold text-white">
            Keyboard Shortcuts
          </h3>
          <button
            type="button"
            onClick={onClose}
            className="p-1 text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-800"
            aria-label="Close"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        <div className="p-4 space-y-2">
          <div className="flex items-center justify-between py-1.5 border-b border-slate-700/30 pb-3 mb-1">
            <span className="text-sm text-slate-300">Command palette</span>
            <kbd className="px-2 py-0.5 bg-slate-800 border border-slate-600 rounded text-xs text-slate-400 font-mono">
              ⌘K
            </kbd>
          </div>
          {shortcuts.map((s) => (
            <div key={s.keys} className="flex items-center justify-between py-1.5">
              <span className="text-sm text-slate-300">{s.description}</span>
              <kbd className="px-2 py-0.5 bg-slate-800 border border-slate-600 rounded text-xs text-slate-400 font-mono">
                {s.keys}
              </kbd>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
