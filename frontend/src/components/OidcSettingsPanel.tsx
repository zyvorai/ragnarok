// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { getOidcDiscovery } from "@/services/api";
import type { OidcDiscoveryResult } from "@/types";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";

export default function OidcSettingsPanel() {
  const { canManageSettings } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const [loading, setLoading] = useState(true);
  const [testing, setTesting] = useState(false);
  const [cfg, setCfg] = useState<OidcDiscoveryResult | null>(null);
  const [testMsg, setTestMsg] = useState<string | null>(null);
  const [testOk, setTestOk] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const data = await getOidcDiscovery();
      setCfg(data);
    } catch {
      setCfg(null);
      addToast("Failed to load OIDC status", "error");
    } finally {
      setLoading(false);
    }
  }, [addToast]);

  useEffect(() => {
    if (canManageSettings) void load();
  }, [canManageSettings, load]);

  if (!canManageSettings) {
    return (
      <p className="text-sm text-slate-500">
        OIDC status requires the settings_admin permission.
      </p>
    );
  }

  if (loading) return <p className="text-sm text-slate-500">Loading OIDC status…</p>;

  const runDiscovery = async () => {
    setTesting(true);
    setTestMsg(null);
    try {
      const data = await getOidcDiscovery();
      setCfg(data);
      setTestOk(Boolean(data.ok));
      setTestMsg(data.message || (data.ok ? "Discovery succeeded" : "Discovery failed"));
      addToast(data.ok ? "OIDC discovery OK" : "OIDC discovery incomplete", data.ok ? "success" : "error");
    } catch {
      setTestOk(false);
      setTestMsg("OIDC discovery request failed");
      addToast("OIDC discovery failed", "error");
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="space-y-3 text-sm">
      <p className="text-xs text-slate-500 leading-relaxed">
        OIDC is configured via deployment env (<code className="text-slate-400">RAGNAROK_OIDC_*</code> /{" "}
        <code className="text-slate-400">OIDC_*</code>), not stored in the UI. Local admin login stays
        available as break-glass.
      </p>

      <div className="flex items-center gap-2">
        <span
          className={`inline-flex items-center rounded px-2 py-0.5 text-[10px] font-medium uppercase tracking-wide ${
            cfg?.configured
              ? "bg-emerald-500/15 text-emerald-300"
              : "bg-slate-500/20 text-slate-400"
          }`}
        >
          {cfg?.configured ? "Configured" : "Not configured"}
        </span>
        {cfg?.source ? (
          <span className="text-[10px] text-slate-500 font-mono">source: {cfg.source}</span>
        ) : null}
      </div>

      <dl className="grid gap-2 sm:grid-cols-2 text-xs">
        <div>
          <dt className="text-slate-500">Issuer</dt>
          <dd className="font-mono text-slate-300 break-all">{cfg?.issuer || "—"}</dd>
        </div>
        <div>
          <dt className="text-slate-500">Client ID</dt>
          <dd className="font-mono text-slate-300">{cfg?.client_id || "—"}</dd>
        </div>
        <div>
          <dt className="text-slate-500">Redirect URI</dt>
          <dd className="font-mono text-slate-300 break-all">{cfg?.redirect_uri || "—"}</dd>
        </div>
        <div>
          <dt className="text-slate-500">Client secret</dt>
          <dd className="text-slate-300">{cfg?.client_secret_set ? "Set (env)" : "Not set"}</dd>
        </div>
        <div>
          <dt className="text-slate-500">Authorization endpoint</dt>
          <dd className="font-mono text-slate-300 break-all">
            {cfg?.authorization_endpoint || "—"}
          </dd>
        </div>
        <div>
          <dt className="text-slate-500">Admin groups</dt>
          <dd className="font-mono text-slate-300">
            {(cfg?.admin_groups || []).join(", ") || "—"}
          </dd>
        </div>
      </dl>

      <button
        type="button"
        className="btn-secondary text-xs"
        disabled={testing || !cfg?.issuer}
        onClick={() => void runDiscovery()}
      >
        {testing ? "Testing discovery…" : "Test discovery"}
      </button>

      {testMsg ? (
        <p className={`text-xs ${testOk ? "text-emerald-400" : "text-amber-400"}`}>{testMsg}</p>
      ) : null}
    </div>
  );
}
