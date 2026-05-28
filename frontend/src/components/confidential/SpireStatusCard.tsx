// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Fingerprint } from "lucide-react";
import api from "@/services/api";
import type { SpireStatus } from "@/types";

export default function SpireStatusCard() {
  const [status, setStatus] = useState<SpireStatus | null>(null);

  useEffect(() => {
    api
      .get<{ success: boolean; data: SpireStatus }>("/confidential/spire/status")
      .then((r) => setStatus(r.data.data))
      .catch(() => setStatus(null));
  }, []);

  if (!status) return null;

  return (
    <div className="rounded-lg border border-cyan-500/25 bg-cyan-500/5 p-4 space-y-2">
      <h3 className="text-sm font-semibold text-cyan-200 flex items-center gap-2">
        <Fingerprint className="h-4 w-4" />
        SPIRE / SPIFFE
      </h3>
      <div className="text-xs space-y-1">
        <div className="flex justify-between">
          <span className="text-slate-400">Enabled</span>
          <span className={status.enabled ? "text-emerald-400" : "text-slate-500"}>
            {status.enabled ? "yes" : "no"}
          </span>
        </div>
        <div className="flex justify-between">
          <span className="text-slate-400">Agent</span>
          <span className={status.agent_reachable ? "text-emerald-400" : "text-amber-400"}>
            {status.agent_reachable ? "reachable" : "missing"}
          </span>
        </div>
        <div className="flex justify-between">
          <span className="text-slate-400">Trust domain</span>
          <span className="text-slate-300 font-mono">{status.trust_domain}</span>
        </div>
        <div className="flex justify-between">
          <span className="text-slate-400">Federation</span>
          <span
            className={
              status.federation_ready
                ? "text-emerald-400"
                : status.federation_enabled
                  ? "text-amber-400"
                  : "text-slate-500"
            }
          >
            {status.federation_enabled
              ? status.federation_state ?? "enabled"
              : "not configured"}
          </span>
        </div>
        {status.federation_peers && status.federation_peers.length > 0 && (
          <div className="flex justify-between gap-2">
            <span className="text-slate-400 shrink-0">Peers</span>
            <span className="text-slate-300 font-mono text-right truncate">
              {status.federation_peers.join(", ")}
            </span>
          </div>
        )}
        {status.federation_bundle_valid != null && status.federation_enabled && (
          <div className="flex justify-between">
            <span className="text-slate-400">Trust bundle</span>
            <span className={status.federation_bundle_valid ? "text-emerald-400" : "text-amber-400"}>
              {status.federation_bundle_valid ? "valid PEM" : "missing or invalid"}
            </span>
          </div>
        )}
      </div>
      {(status.notes ?? []).map((n) => (
        <p key={n} className="text-[11px] text-slate-500">
          {n}
        </p>
      ))}
    </div>
  );
}
