// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  activateV7Phase,
  getPhaseCatalog,
  getV7Phases,
  getV7Snapshot,
} from "@/services/api";
import type { V3PhasePayload, V3Snapshot } from "@/types";
import HyperscaleV7Card from "@/components/intelligence/HyperscaleV7Card";

const V7_THEMES = Array.from({ length: 5 }, (_, i) => {
  const from = 791 + i * 10;
  return { from, to: from + 9, label: `${from}–${from + 9}` };
});

export default function PlatformV7Card() {
  const [snapshot, setSnapshot] = useState<V3Snapshot | null>(null);
  const [phases, setPhases] = useState<V3PhasePayload[]>([]);
  const [catalogCount, setCatalogCount] = useState(0);
  const [rangeFrom, setRangeFrom] = useState(791);
  const [rangeTo, setRangeTo] = useState(800);
  const [filter, setFilter] = useState("");
  const [activateId, setActivateId] = useState("791");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getV7Snapshot().then(setSnapshot).catch(() => null),
      getV7Phases(rangeFrom, rangeTo).then((r) => setPhases(r.phases)).catch(() => setPhases([])),
      getPhaseCatalog()
        .then((c) => setCatalogCount(c.phases.filter((p) => p.id >= 791 && p.id <= 840).length))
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
    if (!Number.isFinite(id) || id < 791 || id > 840) return;
    setStatus(null);
    try {
      await activateV7Phase(id, "activated from Intelligence v7 tab");
      setStatus(`Phase ${id} activation logged.`);
    } catch {
      setStatus("Activation failed.");
    }
  };

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 791–840: Platform v7 catalog ({catalogCount || 50} phases). API:{" "}
        <code className="text-indigo-300">GET /platform/v7/phases/&#123;id&#125;</code>
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {snapshot && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">V7 snapshot</h3>
          <p className="text-xs text-slate-400">
            {snapshot.total} phases · {snapshot.themes.length} themes
          </p>
        </div>
      )}

      <div className="flex flex-wrap gap-1">
        {V7_THEMES.map((t) => (
          <button
            key={t.from}
            type="button"
            onClick={() => {
              setRangeFrom(t.from);
              setRangeTo(t.to);
            }}
            className={`text-[10px] px-1.5 py-0.5 rounded border ${
              rangeFrom === t.from
                ? "bg-indigo-600 border-indigo-500 text-white"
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
          min={791}
          max={840}
          value={activateId}
          onChange={(e) => setActivateId(e.target.value)}
        />
        <button
          type="button"
          onClick={() => void handleActivate()}
          className="text-xs px-3 py-1.5 rounded bg-indigo-600 text-white hover:bg-indigo-500"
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
                <span className="text-indigo-400/80 ml-2">{p.theme}</span>
              </span>
              <span className="text-emerald-300 shrink-0">{p.status}</span>
            </div>
          ))}
        </div>
      </div>

      {(rangeFrom <= 800 && rangeTo >= 791) && <HyperscaleV7Card />}
    </div>
  );
}
