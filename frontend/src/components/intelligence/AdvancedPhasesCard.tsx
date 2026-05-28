// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  createCapacityReservation,
  getAdvancedEcosystemSnapshot,
  getHipaaPack,
  getLstmForecast,
  getPlatformHealthComposite,
  getPhaseCatalog,
} from "@/services/api";
import type { AdvancedEcosystemSnapshot, HipaaPack, PhaseEntry } from "@/types";

export default function AdvancedPhasesCard() {
  const [snapshot, setSnapshot] = useState<AdvancedEcosystemSnapshot | null>(null);
  const [hipaa, setHipaa] = useState<HipaaPack | null>(null);
  const [health, setHealth] = useState<Record<string, unknown> | null>(null);
  const [lstm, setLstm] = useState<Record<string, unknown> | null>(null);
  const [phases41_90, setPhases41_90] = useState<PhaseEntry[]>([]);
  const [reserveNs, setReserveNs] = useState("default");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getAdvancedEcosystemSnapshot().then(setSnapshot).catch(() => null),
      getHipaaPack().then(setHipaa).catch(() => null),
      getPlatformHealthComposite().then(setHealth).catch(() => null),
      getLstmForecast().then(setLstm).catch(() => null),
      getPhaseCatalog()
        .then((c) => setPhases41_90(c.phases.filter((p) => p.id >= 41 && p.id <= 90)))
        .catch(() => setPhases41_90([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleReserve = async () => {
    setStatus(null);
    try {
      await createCapacityReservation({ namespace: reserveNs.trim(), cpuCores: 4, memoryGi: 8 });
      setStatus("Capacity reservation created.");
      refresh();
    } catch {
      setStatus("Failed to create reservation.");
    }
  };

  const shipped = phases41_90.filter((p) => p.status === "shipped").length;

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 41–90: security, AI/ML, edge, sovereign, observability, governance, and operations.
        {phases41_90.length > 0 && (
          <span className="text-emerald-300 ml-1">
            {shipped}/{phases41_90.length} shipped
          </span>
        )}
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {hipaa && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">HIPAA pack (42)</h3>
            <p className="text-2xl font-bold text-emerald-300">
              {hipaa.score}
              <span className="text-sm font-normal text-slate-400">/100</span>
            </p>
            <p className="text-xs text-slate-500 mt-1">
              {hipaa.controlsPassed}/{hipaa.controlsTotal} controls
            </p>
            {hipaa.gaps.length > 0 && (
              <ul className="text-xs text-amber-200/90 mt-2 list-disc list-inside">
                {hipaa.gaps.slice(0, 3).map((g) => (
                  <li key={g}>{g}</li>
                ))}
              </ul>
            )}
          </div>
        )}

        {health && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Platform health (89)</h3>
            <p className="text-2xl font-bold text-white">{String(health.healthScore ?? "—")}</p>
            <p className="text-xs text-slate-500 mt-1">
              DB: {health.database ? "ok" : "down"} · Cluster:{" "}
              {health.clusterConnected ? "connected" : "offline"}
            </p>
          </div>
        )}

        {lstm && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">LSTM forecast (65)</h3>
            <p className="text-sm text-violet-300">{String(lstm.method ?? "lstm")}</p>
            <p className="text-xs text-slate-500 mt-1">Status: {String(lstm.status ?? "—")}</p>
          </div>
        )}
      </div>

      {snapshot && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {(
            [
              ["Security", snapshot.security],
              ["AI / ML", snapshot.ai],
              ["Edge", snapshot.edge],
              ["Sovereign", snapshot.sovereign],
              ["Observability", snapshot.observability],
              ["Governance", snapshot.governance],
              ["Operations", snapshot.operations],
              ["Confidential", snapshot.confidential],
            ] as const
          ).map(([title, data]) => (
            <div key={title} className="card-surface p-4">
              <h4 className="text-sm font-semibold text-white mb-2">{title}</h4>
              <pre className="text-xs text-slate-400 overflow-x-auto max-h-36">
                {JSON.stringify(data, null, 2)}
              </pre>
            </div>
          ))}
        </div>
      )}

      <div className="card-surface p-4">
        <h3 className="text-sm font-semibold text-white mb-2">Capacity reservation (62)</h3>
        <div className="flex gap-2 flex-wrap">
          <input
            className="input-field text-xs"
            placeholder="Namespace"
            value={reserveNs}
            onChange={(e) => setReserveNs(e.target.value)}
          />
          <button
            type="button"
            onClick={() => void handleReserve()}
            className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
          >
            Reserve capacity
          </button>
        </div>
      </div>

      {phases41_90.length > 0 && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-3">Phase catalog 41–90</h3>
          <div className="max-h-64 overflow-y-auto text-xs space-y-1">
            {phases41_90.map((p) => (
              <div key={p.id} className="flex justify-between gap-2 text-slate-400">
                <span>
                  <span className="text-slate-500">{p.id}.</span> {p.name}
                </span>
                <span className={p.status === "shipped" ? "text-emerald-300" : "text-slate-500"}>
                  {p.status}
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
