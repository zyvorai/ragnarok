// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Sparkles, X } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";
import { useZyraContext } from "@/contexts/ZyraContext";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";
import { useState } from "react";

interface Props {
  title?: string;
  insight?: string;
  question?: string;
  loading?: boolean;
}

export default function ZyraProactiveCard({
  title = "Zyra insight",
  insight,
  question,
  loading,
}: Props) {
  const { openZyra } = useShellUi();
  const { setPendingQuestion } = useZyraContext();
  const [dismissed, setDismissed] = useState(false);

  const ask = (q: string) => {
    setPendingQuestion(q);
    openZyra();
  };

  if (loading) {
    return (
      <div className={`${CARD_SURFACE_CLASS} p-3 animate-pulse`}>
        <div className="h-4 bg-slate-700/50 rounded w-1/3 mb-2" />
        <div className="h-3 bg-slate-700/30 rounded w-full" />
      </div>
    );
  }

  if (dismissed) return null;

  if (!insight && !question) return null;

  return (
    <div className={`${CARD_SURFACE_CLASS} p-3 border border-primary-500/20`}>
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <Sparkles className="h-4 w-4 text-primary-400 shrink-0" />
          <div className="min-w-0">
            <p className="text-xs font-medium text-primary-300 uppercase tracking-wider">{title}</p>
            {insight && <p className="text-sm text-slate-300 mt-1">{insight}</p>}
          </div>
        </div>
        <button
          type="button"
          className="text-slate-500 hover:text-white shrink-0"
          aria-label="Dismiss"
          onClick={() => setDismissed(true)}
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
      <div className="flex flex-wrap gap-2 mt-3">
        {question && (
          <button type="button" onClick={() => ask(question)} className="quick-link-chip text-xs">
            Review with Zyra
          </button>
        )}
        <button type="button" onClick={() => openZyra()} className="quick-link-chip text-xs">
          Open Zyra
        </button>
      </div>
    </div>
  );
}
