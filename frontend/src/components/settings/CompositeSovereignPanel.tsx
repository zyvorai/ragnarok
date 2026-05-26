// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Link2, Lock } from "lucide-react";
import { getCompositeStatus, getFabricReadiness, getSovereignStatus } from "@/services/api";
import FabricReadinessPanel from "@/components/confidential/FabricReadinessPanel";
import type { CompositeStatus, FabricReadiness, SovereignConfig } from "@/types";

export default function CompositeSovereignPanel() {
  const [composite, setComposite] = useState<CompositeStatus | null>(null);
  const [sovereign, setSovereign] = useState<SovereignConfig | null>(null);
  const [readiness, setReadiness] = useState<FabricReadiness | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    Promise.all([
      getCompositeStatus().catch(() => null),
      getSovereignStatus().catch(() => null),
      getFabricReadiness().catch(() => null),
    ]).then(([c, s, r]) => {
      setComposite(c);
      setSovereign(s);
      setReadiness(r);
      setLoading(false);
    });
  }, []);

  if (loading) {
    return <p className="text-sm text-slate-500">Loading fabric status…</p>;
  }

  return (
    <div className="space-y-3 text-sm">
      <div className="flex items-center justify-between py-2 border-b border-primary-700/10">
        <span className="text-slate-400 flex items-center gap-2">
          <Link2 className="h-4 w-4" />
          Composite mode
        </span>
        <span className="text-white">
          {composite?.aether_url_configured
            ? composite.aether_reachable
              ? "Aether connected"
              : "Aether configured (unreachable)"
            : "Standalone Ragnarok"}
        </span>
      </div>
      {composite?.aether_dashboard_url && (
        <div className="flex items-center justify-between py-2 border-b border-primary-700/10">
          <span className="text-slate-400">Aether dashboard</span>
          <a
            href={composite.aether_dashboard_url}
            target="_blank"
            rel="noopener noreferrer"
            className="text-primary-400 hover:underline text-xs"
          >
            Open
          </a>
        </div>
      )}
      <div className="flex items-center justify-between py-2 border-b border-primary-700/10">
        <span className="text-slate-400">Shared data dir</span>
        <span className="text-white font-mono text-xs truncate max-w-[14rem]" title={composite?.shared_data_dir}>
          {composite?.shared_data_dir ?? "—"}
        </span>
      </div>
      <div className="flex items-center justify-between py-2 border-b border-primary-700/10">
        <span className="text-slate-400 flex items-center gap-2">
          <Lock className="h-4 w-4" />
          Offline attestation
        </span>
        <span className={sovereign?.offline_attestation ? "text-amber-300" : "text-slate-500"}>
          {sovereign?.offline_attestation ? "Enabled" : "Off"}
        </span>
      </div>
      <div className="flex items-center justify-between py-2">
        <span className="text-slate-400">Region lock</span>
        <span className="text-white font-mono text-xs">
          {sovereign?.region_lock ?? "None"}
        </span>
      </div>
      <p className="text-xs text-slate-600 pt-1">
        Read-only status from server environment. Configure via{" "}
        <code className="text-slate-500">AETHER_URL</code>,{" "}
        <code className="text-slate-500">RAGNAROK_OFFLINE_ATTESTATION</code>,{" "}
        <code className="text-slate-500">RAGNAROK_REGION_LOCK</code>.
      </p>
      <FabricReadinessPanel readiness={readiness} />
    </div>
  );
}
