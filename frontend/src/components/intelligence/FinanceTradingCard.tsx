// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getFinanceTradingDesks,
  getFinanceTradingReadiness,
  getFinanceTradingSnapshot,
  recordFinanceTradingTick,
} from "@/services/api";

type FinanceDesk = {
  id: string;
  name: string;
  region: string;
  assetClass: string;
  latencyBudgetUs: number;
};

export default function FinanceTradingCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [desks, setDesks] = useState<FinanceDesk[]>([]);
  const [readiness, setReadiness] = useState<Record<string, unknown> | null>(null);
  const [deskId, setDeskId] = useState("");
  const [symbol, setSymbol] = useState("AAPL");
  const [price, setPrice] = useState("182.5");
  const [volume, setVolume] = useState("1000");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getFinanceTradingSnapshot().then(setSnapshot).catch(() => null),
      getFinanceTradingDesks().then(setDesks).catch(() => setDesks([])),
      getFinanceTradingReadiness().then(setReadiness).catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (desks.length > 0 && !deskId) {
      setDeskId(desks[0].id);
    }
  }, [desks, deskId]);

  const record = async () => {
    setStatus(null);
    try {
      await recordFinanceTradingTick({
        deskId,
        symbol,
        price: Number(price),
        volume: Number(volume),
      });
      setStatus("Tick recorded");
      refresh();
    } catch {
      setStatus("Failed to record tick");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">Finance trading (phases 571–580)</h3>
          <p className="text-sm text-slate-400">
            Full v4 vertical — trading desks, tick ingest, readiness scoring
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
            <div className="text-slate-500">Desks</div>
            <div className="text-white font-medium">{String(snapshot.desks ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Ticks</div>
            <div className="text-white font-medium">{String(snapshot.ticks ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Theme</div>
            <div className="text-violet-300 font-medium">{String(snapshot.theme ?? "finance-trading")}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Phases</div>
            <div className="text-white font-medium">
              {String(snapshot.fromPhase ?? 571)}–{String(snapshot.toPhase ?? 580)}
            </div>
          </div>
        </div>
      )}

      {readiness && (
        <div className="rounded-lg border border-violet-900/40 bg-violet-950/20 p-4 text-sm">
          <div className="text-violet-300 font-medium mb-1">Readiness score</div>
          <pre className="text-slate-300 overflow-x-auto text-xs">
            {JSON.stringify(readiness, null, 2)}
          </pre>
        </div>
      )}

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Trading desks</h4>
          <div className="space-y-2 max-h-48 overflow-y-auto">
            {desks.map((d) => (
              <div key={d.id} className="rounded-lg bg-slate-950/80 p-3 text-sm">
                <div className="text-white font-medium">{d.name}</div>
                <div className="text-slate-500 text-xs mt-1">
                  {d.region} · {d.assetClass} · {d.latencyBudgetUs}µs budget
                </div>
              </div>
            ))}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Record market tick</h4>
          <div className="space-y-2">
            <select
              value={deskId}
              onChange={(e) => setDeskId(e.target.value)}
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            >
              {desks.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
            <input
              value={symbol}
              onChange={(e) => setSymbol(e.target.value)}
              placeholder="Symbol"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <input
              value={price}
              onChange={(e) => setPrice(e.target.value)}
              placeholder="Price"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <input
              value={volume}
              onChange={(e) => setVolume(e.target.value)}
              placeholder="Volume"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <button
              type="button"
              onClick={() => void record()}
              className="px-3 py-2 text-sm rounded-lg bg-violet-700 text-white hover:bg-violet-600"
            >
              Record tick
            </button>
            {status && <p className="text-xs text-slate-400">{status}</p>}
          </div>
        </div>
      </div>
    </div>
  );
}
