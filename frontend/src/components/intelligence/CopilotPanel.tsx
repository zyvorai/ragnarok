// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { MessageSquare, Send, Loader2 } from "lucide-react";
import { askCopilot } from "@/services/api";
import type { CopilotResponse } from "@/types";
import ExplainableCard from "./ExplainableCard";

interface CopilotPanelProps {
  vmId?: string;
  incidentId?: string;
  placeholder?: string;
}

export default function CopilotPanel({
  vmId,
  incidentId,
  placeholder = "Why is this workload slow?",
}: CopilotPanelProps) {
  const [question, setQuestion] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [response, setResponse] = useState<CopilotResponse | null>(null);

  const handleAsk = async () => {
    if (!question.trim()) return;
    setLoading(true);
    setError(null);
    try {
      const res = await askCopilot({
        question: question.trim(),
        vm_id: vmId,
        incident_id: incidentId,
      });
      setResponse(res);
    } catch {
      setError("Copilot request failed");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex gap-2">
        <div className="relative flex-1">
          <MessageSquare className="absolute left-3 top-2.5 h-4 w-4 text-slate-500" />
          <input
            type="text"
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleAsk()}
            placeholder={placeholder}
            className="w-full pl-9 pr-3 py-2 text-sm rounded-lg bg-surface-50 border border-primary-700/20 text-white placeholder:text-slate-500"
          />
        </div>
        <button
          type="button"
          onClick={handleAsk}
          disabled={loading || !question.trim()}
          className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm font-medium hover:bg-primary-500 disabled:opacity-50 flex items-center gap-1"
        >
          {loading ? <Loader2 className="h-4 w-4 animate-spin" /> : <Send className="h-4 w-4" />}
          Ask
        </button>
      </div>
      {error && <p className="text-danger text-sm">{error}</p>}
      {response?.narrative && (
        <div className="rounded-lg bg-surface-50 border border-primary-700/15 p-3 text-sm text-slate-300">
          {response.narrative}
        </div>
      )}
      {response && response.hypotheses.length > 0 && (
        <div>
          <h4 className="text-xs font-semibold text-slate-400 uppercase mb-2">Ranked hypotheses</h4>
          <ol className="space-y-2 list-decimal list-inside text-sm text-slate-300">
            {response.hypotheses.map((h) => (
              <li key={h.rank}>
                <span className="font-medium text-white">{h.cause}</span>
                <span className="text-slate-500 ml-2">({(h.confidence * 100).toFixed(0)}%)</span>
              </li>
            ))}
          </ol>
        </div>
      )}
      {response && response.recommendations.length > 0 && (
        <div className="space-y-2">
          <h4 className="text-xs font-semibold text-slate-400 uppercase">Suggested actions</h4>
          {response.recommendations.map((rec, i) => (
            <ExplainableCard key={i} rec={rec} compact />
          ))}
        </div>
      )}
      {response?.trace && response.trace.length > 0 && (
        <details className="text-xs text-slate-500">
          <summary className="cursor-pointer text-slate-400">Investigation trace</summary>
          <ul className="mt-2 space-y-1">
            {response.trace.map((t, i) => (
              <li key={i}>
                [{t.status}] {t.step}: {t.summary}
              </li>
            ))}
          </ul>
        </details>
      )}
    </div>
  );
}
