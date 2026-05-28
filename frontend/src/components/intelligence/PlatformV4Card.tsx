// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  activateV4Phase,
  getPhaseCatalog,
  getV4Phases,
  getV4Snapshot,
} from "@/services/api";
import type { V3PhasePayload, V3Snapshot } from "@/types";
import EnergyGridCard from "@/components/intelligence/EnergyGridCard";
import FinanceTradingCard from "@/components/intelligence/FinanceTradingCard";
import DefenseTacticalCard from "@/components/intelligence/DefenseTacticalCard";
import BiotechCard from "@/components/intelligence/BiotechCard";

const V4_THEMES = Array.from({ length: 30 }, (_, i) => {
  const from = 391 + i * 10;
  return { from, to: from + 9, label: `${from}–${from + 9}` };
});

export default function PlatformV4Card() {
  const [snapshot, setSnapshot] = useState<V3Snapshot | null>(null);
  const [phases, setPhases] = useState<V3PhasePayload[]>([]);
  const [catalogCount, setCatalogCount] = useState(0);
  const [rangeFrom, setRangeFrom] = useState(391);
  const [rangeTo, setRangeTo] = useState(400);
  const [filter, setFilter] = useState("");
  const [activateId, setActivateId] = useState("391");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getV4Snapshot().then(setSnapshot).catch(() => null),
      getV4Phases(rangeFrom, rangeTo).then((r) => setPhases(r.phases)).catch(() => setPhases([])),
      getPhaseCatalog()
        .then((c) => setCatalogCount(c.phases.filter((p) => p.id >= 391 && p.id <= 690).length))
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
    if (!Number.isFinite(id) || id < 391 || id > 690) return;
    setStatus(null);
    try {
      await activateV4Phase(id, "activated from Intelligence v4 tab");
      setStatus(`Phase ${id} activation logged.`);
    } catch {
      setStatus("Activation failed.");
    }
  };

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 391–690: v4 vertical industry catalog ({catalogCount || 300} phases). API:{" "}
        <code className="text-violet-300">GET /platform/v4/phases/&#123;id&#125;</code>
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {snapshot && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">V4 snapshot</h3>
          <p className="text-xs text-slate-400">
            {snapshot.total} phases · {snapshot.themes.length} vertical themes
          </p>
        </div>
      )}

      <div className="flex flex-wrap gap-1 max-h-24 overflow-y-auto">
        {V4_THEMES.map((t) => (
          <button
            key={t.from}
            type="button"
            onClick={() => {
              setRangeFrom(t.from);
              setRangeTo(t.to);
            }}
            className={`text-[10px] px-1.5 py-0.5 rounded border ${
              rangeFrom === t.from
                ? "bg-primary-600 border-primary-500 text-white"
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
          min={391}
          max={690}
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
        <div className="space-y-1 text-xs">
          {filtered.map((p) => (
            <div
              key={p.id}
              className="flex justify-between gap-2 text-slate-400 border-b border-primary-700/10 pb-0.5"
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

      {(rangeFrom <= 410 && rangeTo >= 401) && <BiotechCard />}

      {(rangeFrom <= 620 && rangeTo >= 611) && (
        <EnergyGridCard />
      )}

      {(rangeFrom <= 580 && rangeTo >= 571) && (
        <FinanceTradingCard />
      )}

      {(rangeFrom <= 650 && rangeTo >= 641) && (
        <DefenseTacticalCard />
      )}
    </div>
  );
}
