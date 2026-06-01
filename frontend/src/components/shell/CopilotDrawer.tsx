// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { MessageSquare, X } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";

const FLEET_CHIPS = [
  "Show all unhealthy VMs",
  "Which VMs have no backups?",
  "Security review for production VMs",
  "Which namespaces are near quota limits?",
];

const PLATFORM_CHIPS = [
  "Why is the cluster degraded?",
  "Which VMs are most expensive?",
  "Compliance score for confidential VMs",
];

export default function CopilotDrawer() {
  const { copilotOpen, setCopilotOpen } = useShellUi();
  const [question, setQuestion] = useState("");
  const navigate = useNavigate();

  if (!copilotOpen) return null;

  const ask = (q: string) => {
    const prompt = q.trim() || question.trim();
    if (!prompt) return;
    setCopilotOpen(false);
    navigate(`/intelligence?tab=copilot&q=${encodeURIComponent(prompt)}`);
    setQuestion("");
  };

  return (
    <div
      className="copilot-drawer-overlay"
      role="dialog"
      aria-modal="true"
      aria-label="Ops Copilot"
      onClick={() => setCopilotOpen(false)}
    >
      <div className="copilot-drawer-panel" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between gap-2 px-4 py-3 border-b border-[#1F2937]">
          <div className="flex items-center gap-2">
            <MessageSquare className="h-5 w-5 text-primary-400" />
            <h2 className="font-semibold text-white">Ops Copilot</h2>
          </div>
          <button
            type="button"
            onClick={() => setCopilotOpen(false)}
            className="btn-secondary !px-2 !py-1.5"
            aria-label="Close copilot"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        <div className="flex-1 overflow-y-auto p-4 space-y-4">
          <p className="text-sm text-slate-400">
            Ask natural-language questions about fleet health, incidents, and confidential workloads.
          </p>
          <textarea
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            rows={3}
            placeholder="Why is my VM not starting?"
            className="input-field w-full text-sm resize-none"
          />
          <button type="button" className="btn-primary w-full" onClick={() => ask(question)}>
            Ask Copilot
          </button>
          <div>
            <p className="text-[10px] font-bold uppercase tracking-wider text-slate-500 mb-2">Fleet</p>
            <div className="flex flex-wrap gap-2">
              {FLEET_CHIPS.map((chip) => (
                <button
                  key={chip}
                  type="button"
                  className="tab-chip text-xs"
                  onClick={() => ask(chip)}
                >
                  {chip}
                </button>
              ))}
            </div>
          </div>
          <div>
            <p className="text-[10px] font-bold uppercase tracking-wider text-slate-500 mb-2">Platform</p>
            <div className="flex flex-wrap gap-2">
              {PLATFORM_CHIPS.map((chip) => (
                <button
                  key={chip}
                  type="button"
                  className="tab-chip text-xs"
                  onClick={() => ask(chip)}
                >
                  {chip}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
