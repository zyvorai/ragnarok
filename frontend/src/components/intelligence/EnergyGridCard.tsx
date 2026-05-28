// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getEnergyGridReadiness,
  getEnergyGridSites,
  getEnergyGridSnapshot,
  recordEnergyGridReading,
} from "@/services/api";

type EnergySite = {
  id: string;
  name: string;
  region: string;
  capacityMw: number;
  renewablePct: number;
};

export default function EnergyGridCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [sites, setSites] = useState<EnergySite[]>([]);
  const [readiness, setReadiness] = useState<Record<string, unknown> | null>(null);
  const [siteId, setSiteId] = useState("");
  const [loadMw, setLoadMw] = useState("42");
  const [carbon, setCarbon] = useState("320");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getEnergyGridSnapshot().then(setSnapshot).catch(() => null),
      getEnergyGridSites().then(setSites).catch(() => setSites([])),
      getEnergyGridReadiness().then(setReadiness).catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (sites.length > 0 && !siteId) {
      setSiteId(sites[0].id);
    }
  }, [sites, siteId]);

  const record = async () => {
    setStatus(null);
    try {
      await recordEnergyGridReading({
        siteId,
        loadMw: Number(loadMw),
        carbonGPerKwh: Number(carbon),
      });
      setStatus("Reading recorded");
      refresh();
    } catch {
      setStatus("Failed to record reading");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">Energy grid (phases 611–620)</h3>
          <p className="text-sm text-slate-400">
            Full v4 vertical slice — pool advisor through automation engine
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
            <div className="text-slate-500">Sites</div>
            <div className="text-white font-medium">{String(snapshot.sites ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Grid pools</div>
            <div className="text-white font-medium">{String(snapshot.gridPools ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Theme</div>
            <div className="text-emerald-300 font-medium">{String(snapshot.theme ?? "energy-grid")}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Phases</div>
            <div className="text-white font-medium">
              {String(snapshot.fromPhase ?? 611)}–{String(snapshot.toPhase ?? 620)}
            </div>
          </div>
        </div>
      )}

      {readiness && (
        <div className="rounded-lg border border-emerald-900/40 bg-emerald-950/20 p-4 text-sm">
          <div className="text-emerald-300 font-medium mb-1">Readiness score</div>
          <pre className="text-slate-300 overflow-x-auto text-xs">
            {JSON.stringify(readiness, null, 2)}
          </pre>
        </div>
      )}

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Grid sites</h4>
          <div className="space-y-2 max-h-48 overflow-y-auto">
            {sites.map((s) => (
              <div key={s.id} className="rounded-lg bg-slate-950/80 p-3 text-sm">
                <div className="text-white font-medium">{s.name}</div>
                <div className="text-slate-500 text-xs mt-1">
                  {s.region} · {s.capacityMw} MW · {s.renewablePct}% renewable
                </div>
              </div>
            ))}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Record load reading</h4>
          <div className="space-y-2">
            <select
              value={siteId}
              onChange={(e) => setSiteId(e.target.value)}
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            >
              {sites.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
            <input
              value={loadMw}
              onChange={(e) => setLoadMw(e.target.value)}
              placeholder="Load MW"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <input
              value={carbon}
              onChange={(e) => setCarbon(e.target.value)}
              placeholder="Carbon g/kWh"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <button
              type="button"
              onClick={() => void record()}
              className="px-3 py-2 text-sm rounded-lg bg-emerald-700 text-white hover:bg-emerald-600"
            >
              Record reading
            </button>
            {status && <p className="text-xs text-slate-400">{status}</p>}
          </div>
        </div>
      </div>
    </div>
  );
}
