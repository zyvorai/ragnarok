// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Check, Shield, X } from "lucide-react";
import { useZeus } from "@/hooks/useZeus";
import { useToastStore } from "@/stores/toast";

export default function ZeusActionQueue() {
  const { actions, approveAction, rejectAction } = useZeus();
  const addToast = useToastStore((s) => s.addToast);
  const pending = actions.filter((a) => a.status === "pending");

  if (pending.length === 0) {
    return (
      <p className="text-xs text-slate-500 px-1">No pending actions</p>
    );
  }

  return (
    <ul className="space-y-2 max-h-40 overflow-y-auto">
      {pending.map((action) => (
        <li key={action.id} className="rounded-lg border border-primary-700/30 bg-[#0F1419] p-2">
          <div className="flex items-start justify-between gap-2">
            <div className="min-w-0">
              <p className="text-xs font-medium text-white truncate">{action.title}</p>
              <p className="text-[10px] text-slate-500 line-clamp-2">{action.description}</p>
              <span className="inline-flex items-center gap-0.5 text-[10px] text-slate-400 mt-1">
                <Shield className="h-3 w-3" />
                {action.rollbackSafety.replace("_", " ")}
              </span>
            </div>
            <div className="flex gap-1 shrink-0">
              <button
                type="button"
                title="Approve"
                onClick={() => {
                  void approveAction(action.id)
                    .then(() => addToast("Action approved", "success"))
                    .catch(() => addToast("Action failed", "error"));
                }}
                className="btn-secondary !p-1 text-success"
              >
                <Check className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                title="Reject"
                onClick={() => {
                  void rejectAction(action.id).then(() => addToast("Action rejected", "info"));
                }}
                className="btn-secondary !p-1 text-danger"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
        </li>
      ))}
    </ul>
  );
}
