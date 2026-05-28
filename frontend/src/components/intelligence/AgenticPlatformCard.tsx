// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getAgenticMcpServers,
  getAgenticReadiness,
  getAgenticRuns,
  getAgenticSnapshot,
  getAgenticTools,
  runAgenticTool,
} from "@/services/api";

type AgenticTool = {
  id: string;
  name: string;
  category: string;
  endpoint: string;
  description: string;
  enabled: boolean;
};

export default function AgenticPlatformCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [tools, setTools] = useState<AgenticTool[]>([]);
  const [mcpServers, setMcpServers] = useState<Record<string, unknown>[]>([]);
  const [readiness, setReadiness] = useState<Record<string, unknown> | null>(null);
  const [toolId, setToolId] = useState("");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getAgenticSnapshot().then(setSnapshot).catch(() => null),
      getAgenticTools().then(setTools).catch(() => setTools([])),
      getAgenticMcpServers().then(setMcpServers).catch(() => setMcpServers([])),
      getAgenticReadiness().then(setReadiness).catch(() => null),
      getAgenticRuns().catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (tools.length > 0 && !toolId) {
      setToolId(tools[0].id);
    }
  }, [tools, toolId]);

  const run = async () => {
    setStatus(null);
    try {
      await runAgenticTool({ toolId, input: { source: "intelligence-v5" } });
      setStatus("Tool run logged");
      refresh();
    } catch {
      setStatus("Run failed");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">Agentic platform (phases 691–700)</h3>
          <p className="text-sm text-slate-400">
            Full v5 vertical — live tool invocation, MCP hub, run audit
          </p>
        </div>
        <button
          type="button"
          onClick={refresh}
          className="px-3 py-1.5 text-sm rounded-lg bg-slate-800 text-slate-200 hover:bg-slate-700"
        >
          Refresh
        </button>
      </div>

      {snapshot && (
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Tools</div>
            <div className="text-white font-medium">{String(snapshot.tools ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Runs</div>
            <div className="text-white font-medium">{String(snapshot.runs ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Autonomy</div>
            <div className="text-amber-300 font-medium">{String(snapshot.autonomyMode ?? "suggest")}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Signals</div>
            <div className="text-white font-medium">{String(snapshot.activeSignals ?? 0)}</div>
          </div>
        </div>
      )}

      {readiness && (
        <div className="rounded-lg border border-amber-900/40 bg-amber-950/20 p-4 text-sm">
          <div className="text-amber-300 font-medium mb-1">Readiness</div>
          <pre className="text-slate-300 overflow-x-auto text-xs max-h-32">
            {JSON.stringify(readiness, null, 2)}
          </pre>
        </div>
      )}

      {mcpServers.length > 0 && (
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">MCP servers ({mcpServers.length})</h4>
          <div className="space-y-1 text-xs text-slate-400">
            {mcpServers.map((s) => (
              <div key={String(s.id)}>{String(s.name)} · {String(s.endpoint)}</div>
            ))}
          </div>
        </div>
      )}

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Registered tools</h4>
          <div className="space-y-2 max-h-48 overflow-y-auto">
            {tools.map((t) => (
              <div key={t.id} className="rounded-lg bg-slate-950/80 p-3 text-sm">
                <div className="text-white font-medium">{t.name}</div>
                <div className="text-slate-500 text-xs mt-1">{t.category} · {t.endpoint}</div>
              </div>
            ))}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Log tool run</h4>
          <div className="space-y-2">
            <select
              value={toolId}
              onChange={(e) => setToolId(e.target.value)}
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            >
              {tools.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => void run()}
              className="px-3 py-2 text-sm rounded-lg bg-amber-700 text-white hover:bg-amber-600"
            >
              Run tool (audit)
            </button>
            {status && <p className="text-xs text-slate-400">{status}</p>}
          </div>
        </div>
      </div>
    </div>
  );
}
