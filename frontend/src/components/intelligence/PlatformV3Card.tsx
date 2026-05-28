// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  activateV3Phase,
  getPhaseCatalog,
  getV3Phases,
  getV3Snapshot,
} from "@/services/api";
import type { V3PhasePayload, V3Snapshot } from "@/types";

const THEMES = [
  { from: 191, to: 210, label: "Quantum" },
  { from: 211, to: 230, label: "AI v3" },
  { from: 231, to: 250, label: "Federation" },
  { from: 251, to: 270, label: "Compliance" },
  { from: 271, to: 290, label: "Runtime" },
  { from: 291, to: 310, label: "Data" },
  { from: 311, to: 330, label: "Partner" },
  { from: 331, to: 350, label: "Orchestration" },
  { from: 351, to: 370, label: "AIOps" },
  { from: 371, to: 390, label: "Platform meta" },
];

export default function PlatformV3Card() {
  const [snapshot, setSnapshot] = useState<V3Snapshot | null>(null);
  const [phases, setPhases] = useState<V3PhasePayload[]>([]);
  const [catalogCount, setCatalogCount] = useState(0);
  const [rangeFrom, setRangeFrom] = useState(191);
  const [rangeTo, setRangeTo] = useState(230);
  const [filter, setFilter] = useState("");
  const [activateId, setActivateId] = useState("191");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getV3Snapshot().then(setSnapshot).catch(() => null),
      getV3Phases(rangeFrom, rangeTo).then((r) => setPhases(r.phases)).catch(() => setPhases([])),
      getPhaseCatalog()
        .then((c) => setCatalogCount(c.phases.filter((p) => p.id >= 191 && p.id <= 390).length))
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
    if (!Number.isFinite(id) || id < 191 || id > 390) return;
    setStatus(null);
    try {
      await activateV3Phase(id, "activated from Intelligence V3 tab");
      setStatus(`Phase ${id} activation logged.`);
    } catch {
      setStatus("Activation failed.");
    }
  };

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 191–390: registry-driven v3 platform ({catalogCount || 200} phases). Each phase
        exposes <code className="text-violet-300">GET /platform/v3/phases/&#123;id&#125;</code>.
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {snapshot && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">V3 snapshot</h3>
          <p className="text-xs text-slate-400">
            {snapshot.total} phases · {snapshot.themes.length} themes
          </p>
          <div className="flex flex-wrap gap-2 mt-2">
            {snapshot.themes.map((t) => (
              <span
                key={t.theme}
                className="text-[10px] px-2 py-0.5 rounded bg-violet-900/30 text-violet-200 border border-violet-700/30"
              >
                {t.theme}: {t.count}
              </span>
            ))}
          </div>
        </div>
      )}

      <div className="flex flex-wrap gap-2">
        {THEMES.map((t) => (
          <button
            key={t.from}
            type="button"
            onClick={() => {
              setRangeFrom(t.from);
              setRangeTo(t.to);
            }}
            className={`text-xs px-2 py-1 rounded border ${
              rangeFrom === t.from
                ? "bg-primary-600 border-primary-500 text-white"
                : "border-primary-700/30 text-slate-400 hover:bg-slate-700/50"
            }`}
          >
            {t.label} ({t.from}–{t.to})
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
          min={191}
          max={390}
          value={activateId}
          onChange={(e) => setActivateId(e.target.value)}
        />
        <button
          type="button"
          onClick={() => void handleActivate()}
          className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
        >
          Activate phase
        </button>
      </div>

      <div className="card-surface p-4 max-h-96 overflow-y-auto">
        <h3 className="text-sm font-semibold text-white mb-3">
          Phases {rangeFrom}–{rangeTo} ({filtered.length} shown)
        </h3>
        <div className="space-y-2 text-xs">
          {filtered.map((p) => (
            <div
              key={p.id}
              className="flex justify-between gap-2 text-slate-400 border-b border-primary-700/10 pb-1"
            >
              <span>
                <span className="text-slate-500">{p.id}.</span> {p.name}
                <span className="text-violet-400/80 ml-2">{p.theme}</span>
              </span>
              <span className="text-emerald-300 shrink-0">{p.status}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
