// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getDefenseTacticalReadiness,
  getDefenseTacticalSnapshot,
  getDefenseTacticalUnits,
  recordDefenseTacticalMission,
} from "@/services/api";

type TacticalUnit = {
  id: string;
  callsign: string;
  theater: string;
  classification: string;
  readinessPct: number;
};

export default function DefenseTacticalCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [units, setUnits] = useState<TacticalUnit[]>([]);
  const [readiness, setReadiness] = useState<Record<string, unknown> | null>(null);
  const [unitId, setUnitId] = useState("");
  const [missionCode, setMissionCode] = useState("OP-ALPHA");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getDefenseTacticalSnapshot().then(setSnapshot).catch(() => null),
      getDefenseTacticalUnits().then(setUnits).catch(() => setUnits([])),
      getDefenseTacticalReadiness().then(setReadiness).catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (units.length > 0 && !unitId) setUnitId(units[0].id);
  }, [units, unitId]);

  const record = async () => {
    setStatus(null);
    try {
      await recordDefenseTacticalMission({ unitId, missionCode, status: "planned" });
      setStatus("Mission recorded");
      refresh();
    } catch {
      setStatus("Failed to record mission");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div>
        <h3 className="text-lg font-semibold text-white">Defense tactical (phases 641–650)</h3>
        <p className="text-sm text-slate-400">Full v4 vertical — units, missions, readiness</p>
      </div>
      {snapshot && (
        <div className="grid grid-cols-2 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Units</div>
            <div className="text-white">{String(snapshot.units ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Missions</div>
            <div className="text-white">{String(snapshot.missions ?? 0)}</div>
          </div>
        </div>
      )}
      {readiness && (
        <pre className="text-xs text-slate-300 overflow-x-auto bg-slate-950/80 p-3 rounded-lg">
          {JSON.stringify(readiness, null, 2)}
        </pre>
      )}
      <div className="grid md:grid-cols-2 gap-4">
        <div className="space-y-2">
          {units.map((u) => (
            <div key={u.id} className="rounded-lg bg-slate-950/80 p-3 text-sm">
              <div className="text-white font-medium">{u.callsign}</div>
              <div className="text-slate-500 text-xs">{u.theater} · {u.readinessPct}% ready</div>
            </div>
          ))}
        </div>
        <div className="space-y-2">
          <select
            value={unitId}
            onChange={(e) => setUnitId(e.target.value)}
            className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
          >
            {units.map((u) => (
              <option key={u.id} value={u.id}>{u.callsign}</option>
            ))}
          </select>
          <input
            value={missionCode}
            onChange={(e) => setMissionCode(e.target.value)}
            className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
          />
          <button
            type="button"
            onClick={() => void record()}
            className="px-3 py-2 text-sm rounded-lg bg-red-800 text-white hover:bg-red-700"
          >
            Record mission
          </button>
          {status && <p className="text-xs text-slate-400">{status}</p>}
        </div>
      </div>
    </div>
  );
}
