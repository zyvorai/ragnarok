// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useMemo, useState, useEffect } from "react";
import { Link } from "react-router-dom";
import { ExternalLink, MessageSquare, Send, Loader2 } from "lucide-react";
import { askCopilot } from "@/services/api";
import type { CopilotResponse } from "@/types";
import ExplainableCard from "./ExplainableCard";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

interface CopilotPanelProps {
  vmId?: string;
  incidentId?: string;
  placeholder?: string;
  initialQuestion?: string;
}

export default function CopilotPanel({
  vmId,
  incidentId,
  placeholder = "Why is this workload slow?",
  initialQuestion,
}: CopilotPanelProps) {
  const [question, setQuestion] = useState(initialQuestion ?? "");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [response, setResponse] = useState<CopilotResponse | null>(null);

  useEffect(() => {
    if (initialQuestion) {
      setQuestion(initialQuestion);
    }
  }, [initialQuestion]);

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

  const deepLinks = useMemo(() => {
    if (!response) return [];
    const text = [
      response.narrative ?? "",
      ...response.recommendations.flatMap((r) => [
        r.title,
        r.why,
        ...r.actions.map((a) => a.description),
      ]),
      ...response.hypotheses.map((h) => h.cause),
    ]
      .join(" ")
      .toLowerCase();
    const links: { label: string; to: string }[] = [];
    const restartMatch = text.match(/\b(?:restart|reboot)\s+(?:vm\s+)?([a-z0-9][a-z0-9-]{1,62})/i);
    const vmTarget = restartMatch?.[1] ?? vmId;
    if (text.includes("restart") || text.includes("reboot") || text.includes("stop vm")) {
      if (vmTarget) {
        links.push({ label: `Open VM ${vmTarget}`, to: `/vms/${encodeURIComponent(vmTarget)}` });
      }
    }
    if (text.includes("incident") || text.includes("alert") || text.includes("outage")) {
      links.push({ label: "View incidents", to: "/incidents" });
    }
    if (text.includes("confidential") || text.includes("attestation") || text.includes("tee")) {
      links.push({ label: "Confidential Hub", to: "/confidential" });
    }
    return links;
  }, [response, vmId]);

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
            className="w-full input-field text-sm pl-9 placeholder:text-slate-500"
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
        <div className={`${CARD_SURFACE_CLASS} p-3 text-sm text-slate-300`}>
          {response.narrative}
        </div>
      )}
      {deepLinks.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {deepLinks.map((link) => (
            <Link
              key={link.to}
              to={link.to}
              className="quick-link-chip inline-flex items-center gap-1 text-xs"
            >
              <ExternalLink className="h-3 w-3" />
              {link.label}
            </Link>
          ))}
        </div>
      )}
      {response && response.hypotheses.length > 0 && (
        <div>
          <div className="overview-section-header mb-2">
            <p className="section-label">Analysis</p>
            <h4 className="section-title !mt-0 !text-sm">Ranked hypotheses</h4>
          </div>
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
          <div className="overview-section-header">
            <p className="section-label">Recommendations</p>
            <h4 className="section-title !mt-0 !text-sm">Suggested actions</h4>
          </div>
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
