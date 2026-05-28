// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getEuAiActPack,
  getHorizonEcosystemSnapshot,
  getPhaseCatalog,
  getRtoTracker,
  recordMeterEvent,
  requestComplianceExport,
} from "@/services/api";
import type { HorizonEcosystemSnapshot, PhaseEntry } from "@/types";

export default function HorizonPhases141Card() {
  const [snapshot, setSnapshot] = useState<HorizonEcosystemSnapshot | null>(null);
  const [euAiAct, setEuAiAct] = useState<Record<string, unknown> | null>(null);
  const [rto, setRto] = useState<Record<string, unknown> | null>(null);
  const [phases141_190, setPhases141_190] = useState<PhaseEntry[]>([]);
  const [framework, setFramework] = useState("soc2");
  const [tenantId, setTenantId] = useState("tenant-a");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getHorizonEcosystemSnapshot().then(setSnapshot).catch(() => null),
      getEuAiActPack().then(setEuAiAct).catch(() => null),
      getRtoTracker().then(setRto).catch(() => null),
      getPhaseCatalog()
        .then((c) => setPhases141_190(c.phases.filter((p) => p.id >= 141 && p.id <= 190)))
        .catch(() => setPhases141_190([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleExport = async () => {
    setStatus(null);
    try {
      await requestComplianceExport(framework.trim());
      setStatus("Compliance export job queued.");
      refresh();
    } catch {
      setStatus("Failed to request export.");
    }
  };

  const handleMeter = async () => {
    setStatus(null);
    try {
      await recordMeterEvent({ tenantId: tenantId.trim(), metric: "vm-hours", quantity: 1 });
      setStatus("Meter event recorded.");
      refresh();
    } catch {
      setStatus("Failed to record meter event.");
    }
  };

  const shipped = phases141_190.filter((p) => p.status === "shipped").length;

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 141–190: multi-cluster GitOps, compliance packs, hardware fabric, SaaS metering, and
        recovery.
        {phases141_190.length > 0 && (
          <span className="text-emerald-300 ml-1">
            {shipped}/{phases141_190.length} shipped
          </span>
        )}
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {euAiAct && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">EU AI Act (161)</h3>
            <p className="text-xs text-slate-400">
              Risk tiers:{" "}
              {Array.isArray(euAiAct.riskTiers)
                ? (euAiAct.riskTiers as string[]).join(", ")
                : "—"}
            </p>
          </div>
        )}

        {rto && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">RTO tracker (190)</h3>
            <p className="text-sm text-white">
              Target: {String(rto.targetMinutes ?? "—")} min
            </p>
            <p className="text-xs text-slate-500 mt-1">Last drill: {String(rto.lastDrill ?? "—")}</p>
          </div>
        )}

        {snapshot && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Horizon snapshot</h3>
            <p className="text-xs text-slate-400">
              Phases {snapshot.fromPhase}–{snapshot.toPhase}
            </p>
          </div>
        )}
      </div>

      {snapshot && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {(
            [
              ["Multicluster", snapshot.multicluster],
              ["Intelligence", snapshot.intelligence],
              ["Confidential", snapshot.confidential],
              ["Compliance", snapshot.compliance],
              ["Hardware", snapshot.hardware],
              ["Edge", snapshot.edge],
              ["FinOps", snapshot.finops],
              ["Reliability", snapshot.reliability],
              ["Recovery", snapshot.recovery],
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
          <h3 className="text-sm font-semibold text-white mb-2">Compliance export (165)</h3>
          <input
            className="input-field text-xs mb-2"
            placeholder="Framework (soc2, iso27001, pci-dss)"
            value={framework}
            onChange={(e) => setFramework(e.target.value)}
          />
          <button
            type="button"
            onClick={() => void handleExport()}
            className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
          >
            Request export
          </button>
        </div>

        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">SaaS metering (179)</h3>
          <input
            className="input-field text-xs mb-2"
            placeholder="Tenant ID"
            value={tenantId}
            onChange={(e) => setTenantId(e.target.value)}
          />
          <button
            type="button"
            onClick={() => void handleMeter()}
            className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
          >
            Record vm-hours
          </button>
        </div>
      </div>

      {phases141_190.length > 0 && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-3">Phase catalog 141–190</h3>
          <div className="max-h-64 overflow-y-auto text-xs space-y-1">
            {phases141_190.map((p) => (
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
