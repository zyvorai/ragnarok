// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  activateV8Phase,
  getPhaseCatalog,
  getV8Phases,
  getV8Snapshot,
} from "@/services/api";
import type { V3PhasePayload, V3Snapshot } from "@/types";

const V8_THEMES = Array.from({ length: 5 }, (_, i) => {
  const from = 841 + i * 10;
  return { from, to: from + 9, label: `${from}–${from + 9}` };
});

export default function PlatformV8Card() {
  const [snapshot, setSnapshot] = useState<V3Snapshot | null>(null);
  const [phases, setPhases] = useState<V3PhasePayload[]>([]);
  const [catalogCount, setCatalogCount] = useState(0);
  const [rangeFrom, setRangeFrom] = useState(841);
  const [rangeTo, setRangeTo] = useState(850);
  const [filter, setFilter] = useState("");
  const [activateId, setActivateId] = useState("841");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getV8Snapshot().then(setSnapshot).catch(() => null),
      getV8Phases(rangeFrom, rangeTo).then((r) => setPhases(r.phases)).catch(() => setPhases([])),
      getPhaseCatalog()
        .then((c) => setCatalogCount(c.phases.filter((p) => p.id >= 841 && p.id <= 890).length))
        .catch(() => setCatalogCount(0)),
    ]);
  }, [rangeFrom, rangeTo]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return phases;
    return phases.filter(
      (p) =>
        p.name.toLowerCase().includes(q) ||
        p.theme.toLowerCase().includes(q) ||
        String(p.id).includes(q),
    );
  }, [phases, filter]);

  const handleActivate = async () => {
    const id = Number(activateId);
    if (!Number.isFinite(id) || id < 841 || id > 890) return;
    setStatus(null);
    try {
      await activateV8Phase(id, "activated from Intelligence v8 tab");
      setStatus(`Phase ${id} activation logged.`);
    } catch {
      setStatus("Activation failed.");
    }
  };

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 841–890: Platform v8 catalog ({catalogCount || 50} phases). API:{" "}
        <code className="text-cyan-300">GET /platform/v8/phases/&#123;id&#125;</code>
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {snapshot && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">V8 snapshot</h3>
          <p className="text-xs text-slate-400">
            {snapshot.total} phases · {snapshot.themes.length} themes
          </p>
        </div>
      )}

      <div className="flex flex-wrap gap-1">
        {V8_THEMES.map((t) => (
          <button
            key={t.from}
            type="button"
            onClick={() => {
              setRangeFrom(t.from);
              setRangeTo(t.to);
            }}
            className={`text-[10px] px-1.5 py-0.5 rounded border ${
              rangeFrom === t.from
                ? "bg-cyan-600 border-cyan-500 text-white"
                : "border-primary-700/30 text-slate-400 hover:bg-slate-700/50"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      <div className="flex flex-wrap gap-2">
        <input
          className="input-field text-xs min-w-[200px]"
          placeholder="Search phases…"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <input
          className="input-field text-xs w-20"
          type="number"
          min={841}
          max={890}
          value={activateId}
          onChange={(e) => setActivateId(e.target.value)}
        />
        <button
          type="button"
          onClick={() => void handleActivate()}
          className="text-xs px-3 py-1.5 rounded bg-cyan-600 text-white hover:bg-cyan-500"
        >
          Activate phase
        </button>
      </div>

      <div className="card-surface p-4 max-h-96 overflow-y-auto">
        <h3 className="text-sm font-semibold text-white mb-3">
          Phases {rangeFrom}–{rangeTo} ({filtered.length} shown)
        </h3>
        <div className="space-y-1 text-xs">
          {filtered.map((p) => (
            <div
              key={p.id}
              className="flex justify-between gap-2 text-slate-400 border-b border-primary-700/10 pb-0.5"
            >
              <span>
                <span className="text-slate-500">{p.id}.</span> {p.name}
                <span className="text-cyan-400/80 ml-2">{p.theme}</span>
              </span>
              <span className="text-emerald-300 shrink-0">{p.status}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
