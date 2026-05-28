// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  activateV5Phase,
  getPhaseCatalog,
  getV5Phases,
  getV5Snapshot,
} from "@/services/api";
import type { V3PhasePayload, V3Snapshot } from "@/types";
import AgenticPlatformCard from "@/components/intelligence/AgenticPlatformCard";
import ApiUnificationCard from "@/components/intelligence/ApiUnificationCard";
import AutonomousOpsCard from "@/components/intelligence/AutonomousOpsCard";
import PlatformMetaV5Card from "@/components/intelligence/PlatformMetaV5Card";
import SovereignCloudV3Card from "@/components/intelligence/SovereignCloudV3Card";

const V5_THEMES = Array.from({ length: 5 }, (_, i) => {
  const from = 691 + i * 10;
  return { from, to: from + 9, label: `${from}–${from + 9}` };
});

export default function PlatformV5Card() {
  const [snapshot, setSnapshot] = useState<V3Snapshot | null>(null);
  const [phases, setPhases] = useState<V3PhasePayload[]>([]);
  const [catalogCount, setCatalogCount] = useState(0);
  const [rangeFrom, setRangeFrom] = useState(691);
  const [rangeTo, setRangeTo] = useState(700);
  const [filter, setFilter] = useState("");
  const [activateId, setActivateId] = useState("691");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getV5Snapshot().then(setSnapshot).catch(() => null),
      getV5Phases(rangeFrom, rangeTo).then((r) => setPhases(r.phases)).catch(() => setPhases([])),
      getPhaseCatalog()
        .then((c) => setCatalogCount(c.phases.filter((p) => p.id >= 691 && p.id <= 740).length))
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
    if (!Number.isFinite(id) || id < 691 || id > 740) return;
    setStatus(null);
    try {
      await activateV5Phase(id, "activated from Intelligence v5 tab");
      setStatus(`Phase ${id} activation logged.`);
    } catch {
      setStatus("Activation failed.");
    }
  };

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 691–740: Platform v5 catalog ({catalogCount || 50} phases). API:{" "}
        <code className="text-amber-300">GET /platform/v5/phases/&#123;id&#125;</code>
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {snapshot && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">V5 snapshot</h3>
          <p className="text-xs text-slate-400">
            {snapshot.total} phases · {snapshot.themes.length} themes
          </p>
        </div>
      )}

      <div className="flex flex-wrap gap-1">
        {V5_THEMES.map((t) => (
          <button
            key={t.from}
            type="button"
            onClick={() => {
              setRangeFrom(t.from);
              setRangeTo(t.to);
            }}
            className={`text-[10px] px-1.5 py-0.5 rounded border ${
              rangeFrom === t.from
                ? "bg-amber-600 border-amber-500 text-white"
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
          min={691}
          max={740}
          value={activateId}
          onChange={(e) => setActivateId(e.target.value)}
        />
        <button
          type="button"
          onClick={() => void handleActivate()}
          className="text-xs px-3 py-1.5 rounded bg-amber-600 text-white hover:bg-amber-500"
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
                <span className="text-amber-400/80 ml-2">{p.theme}</span>
              </span>
              <span className="text-emerald-300 shrink-0">{p.status}</span>
            </div>
          ))}
        </div>
      </div>

      {rangeFrom <= 700 && rangeTo >= 691 && <AgenticPlatformCard />}
      {rangeFrom <= 710 && rangeTo >= 701 && <ApiUnificationCard />}
      {rangeFrom <= 730 && rangeTo >= 721 && <AutonomousOpsCard />}
      {rangeFrom <= 720 && rangeTo >= 711 && <SovereignCloudV3Card />}
      {rangeFrom <= 740 && rangeTo >= 731 && <PlatformMetaV5Card />}
    </div>
  );
}
