// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Shield, Plus, Trash2, ScrollText } from "lucide-react";
import {
  createTrustDomain,
  deleteTrustDomain,
  exportConfidentialAudit,
  getConfidentialAudit,
  getRuntimePools,
  getTrustDomains,
} from "@/services/api";
import type { ConfidentialAuditEvent, RuntimePoolEntry, TrustDomain } from "@/types";
import { useToastStore } from "@/stores/toast";

export default function GovernancePanel() {
  const addToast = useToastStore((s) => s.addToast);
  const [domains, setDomains] = useState<TrustDomain[]>([]);
  const [audit, setAudit] = useState<ConfidentialAuditEvent[]>([]);
  const [pools, setPools] = useState<RuntimePoolEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState({
    name: "",
    description: "",
    allowedPools: [] as string[],
    namespaceBindings: "",
    spiffeTrustDomain: "",
  });

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [d, a, p] = await Promise.all([
        getTrustDomains(),
        getConfidentialAudit(),
        getRuntimePools(),
      ]);
      setDomains(d);
      setAudit(a);
      setPools(p);
    } catch (e) {
      addToast(e instanceof Error ? e.message : "Failed to load governance", "error");
    } finally {
      setLoading(false);
    }
  }, [addToast]);

  useEffect(() => {
    void load();
  }, [load]);

  const submitDomain = async () => {
    if (!form.name.trim()) {
      addToast("Trust domain name is required", "error");
      return;
    }
    try {
      await createTrustDomain({
        name: form.name.trim(),
        description: form.description.trim() || undefined,
        allowedPools: form.allowedPools,
        namespaceBindings: form.namespaceBindings
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean),
        spiffeTrustDomain: form.spiffeTrustDomain.trim() || undefined,
      });
      addToast("Trust domain created", "success");
      setForm({
        name: "",
        description: "",
        allowedPools: [],
        namespaceBindings: "",
        spiffeTrustDomain: "",
      });
      void load();
    } catch (e) {
      addToast(e instanceof Error ? e.message : "Create failed", "error");
    }
  };

  const removeDomain = async (id: string) => {
    try {
      await deleteTrustDomain(id);
      addToast("Trust domain deleted", "success");
      void load();
    } catch (e) {
      addToast(e instanceof Error ? e.message : "Delete failed", "error");
    }
  };

  const togglePool = (poolName: string) => {
    setForm((f) => ({
      ...f,
      allowedPools: f.allowedPools.includes(poolName)
        ? f.allowedPools.filter((p) => p !== poolName)
        : [...f.allowedPools, poolName],
    }));
  };

  if (loading && !domains.length) {
    return <p className="text-sm text-slate-400 animate-pulse">Loading governance…</p>;
  }

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-sm font-semibold text-white flex items-center gap-2 mb-2">
          <Shield className="h-4 w-4 text-amber-400" />
          Trust domains
        </h3>
        <p className="text-xs text-slate-500 mb-3">
          Bind namespaces to allowed runtime pools for confidential workloads.
        </p>
        {domains.length === 0 ? (
          <p className="text-sm text-slate-500 mb-3">No trust domains configured.</p>
        ) : (
          <ul className="space-y-2 mb-4">
            {domains.map((d) => (
              <li
                key={d.id}
                className="flex items-start justify-between gap-2 p-3 rounded-lg bg-surface-50 border border-primary-700/15 text-sm"
              >
                <div>
                  <span className="text-white font-medium">{d.name}</span>
                  {d.description ? (
                    <p className="text-slate-500 text-xs mt-0.5">{d.description}</p>
                  ) : null}
                  <p className="text-slate-400 text-xs mt-1">
                    Pools: {d.allowedPools.join(", ") || "—"} · NS:{" "}
                    {d.namespaceBindings.join(", ") || "—"}
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => void removeDomain(d.id)}
                  className="text-slate-500 hover:text-red-400"
                  title="Delete trust domain"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </li>
            ))}
          </ul>
        )}

        <div className="grid grid-cols-1 md:grid-cols-2 gap-2 mb-2">
          <input
            placeholder="Domain name"
            value={form.name}
            onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
            className="px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-sm text-white"
          />
          <input
            placeholder="SPIFFE trust domain (optional)"
            value={form.spiffeTrustDomain}
            onChange={(e) => setForm((f) => ({ ...f, spiffeTrustDomain: e.target.value }))}
            className="px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-sm text-white"
          />
          <input
            placeholder="Namespaces (comma-separated)"
            value={form.namespaceBindings}
            onChange={(e) => setForm((f) => ({ ...f, namespaceBindings: e.target.value }))}
            className="md:col-span-2 px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-sm text-white"
          />
          <input
            placeholder="Description"
            value={form.description}
            onChange={(e) => setForm((f) => ({ ...f, description: e.target.value }))}
            className="md:col-span-2 px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-sm text-white"
          />
        </div>
        <div className="flex flex-wrap gap-2 mb-3">
          {pools.map((p) => (
            <button
              key={p.spec.name}
              type="button"
              onClick={() => togglePool(p.spec.name)}
              className={`px-2 py-1 text-xs rounded border ${
                form.allowedPools.includes(p.spec.name)
                  ? "border-amber-500/50 text-amber-300 bg-amber-500/10"
                  : "border-primary-700/25 text-slate-400"
              }`}
            >
              {p.spec.displayName}
            </button>
          ))}
        </div>
        <button
          type="button"
          onClick={() => void submitDomain()}
          className="inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-amber-600/20 text-amber-200 border border-amber-500/30 rounded-lg hover:bg-amber-600/30"
        >
          <Plus className="h-4 w-4" />
          Add trust domain
        </button>
      </div>

      <div>
        <div className="flex items-center justify-between gap-2 mb-2">
          <h3 className="text-sm font-semibold text-white flex items-center gap-2">
            <ScrollText className="h-4 w-4 text-slate-400" />
            Confidential audit log
          </h3>
          <button
            type="button"
            onClick={() =>
              void exportConfidentialAudit("ndjson").then((data) => {
                const blob = new Blob([JSON.stringify(data, null, 2)], {
                  type: "application/json",
                });
                const url = URL.createObjectURL(blob);
                const a = document.createElement("a");
                a.href = url;
                a.download = "confidential-audit-export.json";
                a.click();
                URL.revokeObjectURL(url);
                addToast("Audit export downloaded", "success");
              }).catch((e) =>
                addToast(e instanceof Error ? e.message : "Export failed", "error"),
              )
            }
            className="text-xs px-2 py-1 rounded border border-primary-700/25 text-slate-400 hover:text-white"
          >
            Export (admin)
          </button>
        </div>
        {audit.length === 0 ? (
          <p className="text-sm text-slate-500">No audit events yet.</p>
        ) : (
          <div className="max-h-64 overflow-auto rounded-lg border border-primary-700/15">
            <table className="w-full text-xs">
              <thead className="sticky top-0 bg-surface-100">
                <tr className="text-left text-slate-500 border-b border-primary-700/15">
                  <th className="p-2">Time</th>
                  <th className="p-2">Event</th>
                  <th className="p-2">Actor</th>
                  <th className="p-2">Resource</th>
                </tr>
              </thead>
              <tbody>
                {audit.map((ev) => (
                  <tr key={ev.id} className="border-b border-primary-700/10 text-slate-300">
                    <td className="p-2 whitespace-nowrap">{ev.createdAt.slice(0, 19)}</td>
                    <td className="p-2">{ev.eventType}</td>
                    <td className="p-2">{ev.actor}</td>
                    <td className="p-2">
                      {ev.resourceType}/{ev.resourceId}
                      {ev.detail ? ` — ${ev.detail}` : ""}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
