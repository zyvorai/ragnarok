// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { Loader2, Send, Sparkles } from "lucide-react";
import { useZeus } from "@/hooks/useZeus";
import ExplainableCard from "@/components/intelligence/ExplainableCard";

interface ZeusPanelProps {
  compact?: boolean;
  placeholder?: string;
}

export default function ZeusPanel({
  compact,
  placeholder = "Ask Zeus anything about your infrastructure…",
}: ZeusPanelProps) {
  const { ask, loading, streamingText, messages, error } = useZeus();
  const [question, setQuestion] = useState("");

  const handleAsk = () => {
    if (!question.trim() || loading) return;
    const q = question.trim();
    setQuestion("");
    void ask(q);
  };

  const lastAssistant = [...messages].reverse().find((m) => m.role === "assistant");

  return (
    <div className={`flex flex-col ${compact ? "h-full" : "min-h-[200px]"}`}>
      <div className="flex-1 overflow-y-auto space-y-3 mb-3 zeus-thread">
        {messages.length === 0 && !streamingText && (
          <p className="text-xs text-slate-500 px-1">
            Zeus understands your current page context automatically.
          </p>
        )}
        {messages.map((m) => (
          <div
            key={m.id}
            className={`text-sm rounded-lg px-3 py-2 ${
              m.role === "user"
                ? "bg-primary-600/20 text-white ml-4"
                : "bg-[#0F1419] text-slate-300 mr-2 border border-primary-700/20"
            }`}
          >
            {m.content}
          </div>
        ))}
        {streamingText && (
          <div className="text-sm rounded-lg px-3 py-2 bg-[#0F1419] text-slate-300 mr-2 border border-primary-700/20">
            {streamingText}
            <span className="animate-pulse">▌</span>
          </div>
        )}
        {lastAssistant?.response?.recommendations?.map((rec, i) => (
          <ExplainableCard key={i} rec={rec} compact />
        ))}
      </div>
      {error && <p className="text-danger text-xs mb-2">{error}</p>}
      <div className="flex gap-2 mt-auto">
        <div className="relative flex-1">
          <Sparkles className="absolute left-2.5 top-2.5 h-4 w-4 text-primary-400" />
          <input
            type="text"
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleAsk()}
            placeholder={placeholder}
            className="w-full input-field text-sm pl-9"
            disabled={loading}
            aria-label="Ask Zeus"
          />
        </div>
        <button
          type="button"
          onClick={handleAsk}
          disabled={loading || !question.trim()}
          className="px-3 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500 disabled:opacity-50"
        >
          {loading ? <Loader2 className="h-4 w-4 animate-spin" /> : <Send className="h-4 w-4" />}
        </button>
      </div>
    </div>
  );
}
