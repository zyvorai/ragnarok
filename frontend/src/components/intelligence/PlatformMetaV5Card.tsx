// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  castPlatformMetaVote,
  getPlatformMetaChangelog,
  getPlatformMetaSnapshot,
  getPlatformMetaVotes,
} from "@/services/api";

export default function PlatformMetaV5Card() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [votes, setVotes] = useState<Record<string, unknown>[]>([]);
  const [changelog, setChangelog] = useState<Record<string, unknown>[]>([]);
  const [phaseId, setPhaseId] = useState("741");
  const [vote, setVote] = useState("1");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getPlatformMetaSnapshot().then(setSnapshot).catch(() => null),
      getPlatformMetaVotes().then(setVotes).catch(() => setVotes([])),
      getPlatformMetaChangelog().then(setChangelog).catch(() => setChangelog([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const submitVote = async () => {
    setStatus(null);
    try {
      await castPlatformMetaVote({ phaseId: Number(phaseId), vote: Number(vote) });
      setStatus("Vote recorded");
      refresh();
    } catch {
      setStatus("Vote failed");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">Platform meta v5 (phases 731–740)</h3>
          <p className="text-sm text-slate-400">Roadmap voting for v6 phases + changelog API</p>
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
        <div className="grid grid-cols-2 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Votes</div>
            <div className="text-white font-medium">{String(snapshot.votes ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Changelog entries</div>
            <div className="text-white font-medium">{String(snapshot.changelogEntries ?? 0)}</div>
          </div>
        </div>
      )}

      <div className="flex flex-wrap gap-2 items-end">
        <div>
          <label className="text-xs text-slate-500 block mb-1">v6 phase (741–790)</label>
          <input
            type="number"
            min={741}
            max={790}
            value={phaseId}
            onChange={(e) => setPhaseId(e.target.value)}
            className="rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white w-24"
          />
        </div>
        <select
          value={vote}
          onChange={(e) => setVote(e.target.value)}
          className="rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
        >
          <option value="1">+1 prioritize</option>
          <option value="0">0 neutral</option>
          <option value="-1">-1 deprioritize</option>
        </select>
        <button
          type="button"
          onClick={() => void submitVote()}
          className="px-3 py-2 text-sm rounded-lg bg-amber-700 text-white hover:bg-amber-600"
        >
          Cast vote
        </button>
        {status && <p className="text-xs text-slate-400 w-full">{status}</p>}
      </div>

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Recent votes</h4>
          <div className="space-y-1 text-xs max-h-40 overflow-y-auto">
            {votes.map((v) => (
              <div key={String(v.id)} className="text-slate-400">
                phase {String(v.phaseId)} · vote {String(v.vote)} · {String(v.username)}
              </div>
            ))}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Changelog</h4>
          <div className="space-y-2 text-xs max-h-40 overflow-y-auto">
            {changelog.map((c) => (
              <div key={String(c.id)} className="rounded bg-slate-950/80 p-2">
                <div className="text-white font-medium">
                  v{String(c.version)} — {String(c.title)}
                </div>
                <div className="text-slate-500">{String(c.body ?? "")}</div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
