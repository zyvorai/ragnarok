// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  createBudgetAlert,
  getChaosAdvisor,
  getFeatureFlags,
  getFleetEcosystemSnapshot,
  getPhaseCatalog,
  upsertFeatureFlag,
} from "@/services/api";
import type { FeatureFlagRow, FleetEcosystemSnapshot, PhaseEntry } from "@/types";

export default function FleetPhases91Card() {
  const [snapshot, setSnapshot] = useState<FleetEcosystemSnapshot | null>(null);
  const [chaos, setChaos] = useState<Record<string, unknown> | null>(null);
  const [flags, setFlags] = useState<FeatureFlagRow[]>([]);
  const [phases91_140, setPhases91_140] = useState<PhaseEntry[]>([]);
  const [flagKey, setFlagKey] = useState("fleet-v2");
  const [budgetScope, setBudgetScope] = useState("default");
  const [budgetUsd, setBudgetUsd] = useState(500);
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getFleetEcosystemSnapshot().then(setSnapshot).catch(() => null),
      getChaosAdvisor().then(setChaos).catch(() => null),
      getFeatureFlags().then(setFlags).catch(() => setFlags([])),
      getPhaseCatalog()
        .then((c) => setPhases91_140(c.phases.filter((p) => p.id >= 91 && p.id <= 140)))
        .catch(() => setPhases91_140([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleFlag = async () => {
    setStatus(null);
    try {
      await upsertFeatureFlag({ key: flagKey.trim(), enabled: true, description: "Fleet phase 140" });
      setStatus("Feature flag saved.");
      refresh();
    } catch {
      setStatus("Failed to save feature flag.");
    }
  };

  const handleBudget = async () => {
    setStatus(null);
    try {
      await createBudgetAlert({ scope: budgetScope.trim(), thresholdUsd: budgetUsd });
      setStatus("Budget alert created.");
      refresh();
    } catch {
      setStatus("Failed to create budget alert.");
    }
  };

  const shipped = phases91_140.filter((p) => p.status === "shipped").length;

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 91–140: chaos/deploy, AI platform, sovereign, fleet observability, finops, and feature
        flags.
        {phases91_140.length > 0 && (
          <span className="text-emerald-300 ml-1">
            {shipped}/{phases91_140.length} shipped
          </span>
        )}
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {chaos && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Chaos advisor (91)</h3>
            <p className="text-xs text-slate-400">
              Experiments:{" "}
              {Array.isArray(chaos.experiments) ? (chaos.experiments as string[]).join(", ") : "—"}
            </p>
            <p className="text-xs text-slate-500 mt-1">
              Enabled: {chaos.enabled ? "yes" : "no"}
            </p>
          </div>
        )}

        {flags.length >= 0 && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Feature flags (140)</h3>
            <p className="text-sm text-white">{flags.length} flags</p>
            <ul className="text-xs text-slate-500 mt-1 max-h-16 overflow-y-auto">
              {flags.slice(0, 5).map((f) => (
                <li key={f.id}>
                  {f.key}: {f.enabled ? "on" : "off"}
                </li>
              ))}
            </ul>
          </div>
        )}

        {snapshot && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Fleet snapshot</h3>
            <p className="text-xs text-slate-400">
              Phases {snapshot.fromPhase}–{snapshot.toPhase}
            </p>
            <p className="text-xs text-slate-500 mt-1">
              AI prompt audits:{" "}
              {String((snapshot.ai as { promptAudits?: number }).promptAudits ?? "—")}
            </p>
          </div>
        )}
      </div>

      {snapshot && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {(
            [
              ["Deploy", snapshot.deploy],
              ["Security", snapshot.security],
              ["AI", snapshot.ai],
              ["Edge", snapshot.edge],
              ["Sovereign", snapshot.sovereign],
              ["Operations", snapshot.operations],
              ["Observability", snapshot.observability],
              ["FinOps", snapshot.finops],
              ["Confidential", snapshot.confidential],
              ["Developer", snapshot.developer],
            ] as const
          ).map(([title, data]) => (
            <div key={title} className="card-surface p-4">
              <h4 className="text-sm font-semibold text-white mb-2">{title}</h4>
              <pre className="text-xs text-slate-400 overflow-x-auto max-h-32">
                {JSON.stringify(data, null, 2)}
              </pre>
            </div>
          ))}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Feature flag (140)</h3>
          <input
            className="input-field text-xs mb-2"
            value={flagKey}
            onChange={(e) => setFlagKey(e.target.value)}
          />
          <button
            type="button"
            onClick={() => void handleFlag()}
            className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
          >
            Enable flag
          </button>
        </div>

        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Budget alert (129)</h3>
          <div className="space-y-2">
            <input
              className="input-field text-xs"
              placeholder="Scope (namespace)"
              value={budgetScope}
              onChange={(e) => setBudgetScope(e.target.value)}
            />
            <input
              type="number"
              className="input-field text-xs"
              value={budgetUsd}
              onChange={(e) => setBudgetUsd(Number(e.target.value))}
            />
            <button
              type="button"
              onClick={() => void handleBudget()}
              className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
            >
              Create alert
            </button>
          </div>
        </div>
      </div>

      {phases91_140.length > 0 && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-3">Phase catalog 91–140</h3>
          <div className="max-h-64 overflow-y-auto text-xs space-y-1">
            {phases91_140.map((p) => (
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
