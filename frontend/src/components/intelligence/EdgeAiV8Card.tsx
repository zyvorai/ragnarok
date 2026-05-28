// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useCallback, useEffect, useState } from "react";
import { Cpu, MapPin, Play } from "lucide-react";
import { createEdgeAiJob, getEdgeAiSites, getEdgeAiSnapshot } from "@/services/api";

export default function EdgeAiV8Card() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [sites, setSites] = useState<
    { id: string; name: string; region: string; tier: string; gpuSlots: number }[]
  >([]);
  const [siteId, setSiteId] = useState("");
  const [inputRef, setInputRef] = useState("s3://edge-inputs/batch-001");
  const [status, setStatus] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(() => {
    setLoading(true);
    void Promise.all([
      getEdgeAiSnapshot().then(setSnapshot).catch(() => null),
      getEdgeAiSites()
        .then((rows) => {
          setSites(rows);
          setSiteId((prev) => prev || rows[0]?.id || "");
        })
        .catch(() => setSites([])),
    ]).finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const submitJob = async () => {
    if (!siteId) return;
    setStatus(null);
    try {
      const job = await createEdgeAiJob({ siteId, inputRef });
      setStatus(`Job ${job.id} queued (${job.status})`);
      refresh();
    } catch (e) {
      setStatus(e instanceof Error ? e.message : "Job create failed");
    }
  };

  return (
    <div className="card-surface p-4 space-y-4">
      <div>
        <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
          <Cpu className="h-5 w-5 text-cyan-400" />
          Edge AI v8 (841–850)
        </h2>
        <p className="text-sm text-slate-500">
          End-to-end edge inference vertical — sites, models, and job queue
        </p>
      </div>

      {loading && <p className="text-sm text-slate-500 animate-pulse">Loading…</p>}

      {snapshot && (
        <div className="grid grid-cols-2 md:grid-cols-4 gap-2 text-sm">
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Sites</div>
            <div className="text-white font-medium">{String(snapshot.sites ?? 0)}</div>
          </div>
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">GPU slots</div>
            <div className="text-white font-medium">{String(snapshot.totalGpuSlots ?? 0)}</div>
          </div>
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Edge pools</div>
            <div className="text-white font-medium">{String(snapshot.edgePools ?? 0)}</div>
          </div>
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Theme</div>
            <div className="text-cyan-300 font-medium text-xs">{String(snapshot.theme ?? "")}</div>
          </div>
        </div>
      )}

      <div className="space-y-2">
        <h3 className="text-sm font-medium text-slate-300 flex items-center gap-1">
          <MapPin className="h-4 w-4" /> Edge sites
        </h3>
        <div className="max-h-36 overflow-auto space-y-1">
          {sites.map((s) => (
            <button
              key={s.id}
              type="button"
              onClick={() => setSiteId(s.id)}
              className={`w-full text-left text-xs px-2 py-1.5 rounded border ${
                siteId === s.id
                  ? "border-cyan-500/50 bg-cyan-900/20 text-cyan-100"
                  : "border-primary-700/20 text-slate-400"
              }`}
            >
              {s.name} · {s.region} · {s.tier} · {s.gpuSlots} GPU
            </button>
          ))}
        </div>
      </div>

      <div className="flex flex-wrap gap-2 items-end">
        <input
          value={inputRef}
          onChange={(e) => setInputRef(e.target.value)}
          placeholder="input ref"
          className="input-field text-sm flex-1 min-w-[12rem]"
        />
        <button
          type="button"
          onClick={() => void submitJob()}
          disabled={!siteId}
          className="inline-flex items-center gap-1 px-3 py-2 rounded bg-cyan-600/80 text-sm text-white disabled:opacity-50"
        >
          <Play className="h-4 w-4" />
          Queue job
        </button>
      </div>
      {status && <p className="text-xs text-slate-400">{status}</p>}
    </div>
  );
}
