// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useCallback, useEffect, useState } from "react";
import { Download, ScrollText, Shield } from "lucide-react";
import { Link } from "react-router-dom";
import {
  exportConfidentialAudit,
  getConfidentialAudit,
  getTrustDomains,
} from "@/services/api";
import type { ConfidentialAuditEvent, TrustDomain } from "@/types";
import { useToastStore } from "@/stores/toast";

export default function ConfidentialGovernanceCard() {
  const addToast = useToastStore((s) => s.addToast);
  const [domains, setDomains] = useState<TrustDomain[]>([]);
  const [audit, setAudit] = useState<ConfidentialAuditEvent[]>([]);
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [d, a] = await Promise.all([
        getTrustDomains().catch(() => []),
        getConfidentialAudit().catch(() => []),
      ]);
      setDomains(d);
      setAudit(a.slice(0, 5));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const handleExport = async () => {
    setExporting(true);
    try {
      const data = await exportConfidentialAudit("ndjson", 500);
      const body =
        typeof data === "object" && data !== null && "body" in data
          ? String((data as { body: string }).body)
          : JSON.stringify(data, null, 2);
      const blob = new Blob([body], { type: "application/x-ndjson" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `confidential-audit-${Date.now()}.ndjson`;
      a.click();
      URL.revokeObjectURL(url);
      addToast("Audit export downloaded", "success");
    } catch (e) {
      addToast(e instanceof Error ? e.message : "Export failed", "error");
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="card-surface p-4">
      <div className="flex items-center justify-between gap-2 mb-3">
        <h2 className="text-lg font-semibold text-white flex items-center gap-2">
          <Shield className="h-5 w-5 text-emerald-400" />
          Governance
        </h2>
        <Link to="/settings" className="text-xs text-primary-300 hover:text-primary-200">
          Full panel →
        </Link>
      </div>
      {loading ? (
        <p className="text-sm text-slate-500 animate-pulse">Loading…</p>
      ) : (
        <>
          <p className="text-sm text-slate-400 mb-3">
            {domains.length} trust domain{domains.length === 1 ? "" : "s"} · trust-domain pool
            enforcement on VM create, Kata workloads, and scheduler admit
          </p>
          <div className="flex flex-wrap gap-2 mb-4">
            <button
              type="button"
              onClick={() => void handleExport()}
              disabled={exporting}
              className="btn-secondary text-xs disabled:opacity-50"
            >
              <Download className="h-3.5 w-3.5" />
              {exporting ? "Exporting…" : "Export audit (NDJSON)"}
            </button>
          </div>
          {audit.length === 0 ? (
            <p className="text-xs text-slate-500">No confidential audit events yet.</p>
          ) : (
            <ul className="space-y-2 max-h-40 overflow-auto">
              {audit.map((e) => (
                <li
                  key={e.id}
                  className="input-field text-xs"
                >
                  <div className="flex items-center gap-1.5 text-slate-300">
                    <ScrollText className="h-3 w-3 shrink-0 text-slate-500" />
                    <span className="font-mono">{e.eventType}</span>
                    <span className="text-slate-500">· {e.actor}</span>
                  </div>
                  <p className="text-slate-500 truncate mt-0.5">
                    {e.resourceType}/{e.resourceId}
                    {e.detail ? ` — ${e.detail}` : ""}
                  </p>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </div>
  );
}
