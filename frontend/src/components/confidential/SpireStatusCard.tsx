// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Fingerprint } from "lucide-react";
import api from "@/services/api";

interface SpireStatus {
  enabled: boolean;
  agent_socket: string;
  agent_reachable: boolean;
  trust_domain: string;
  federation_enabled: boolean;
  federation_state?: string;
  federation_bundle_path?: string;
  notes: string[];
}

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
              status.federation_state === "configured" ? "text-emerald-400" : "text-slate-500"
            }
          >
            {status.federation_enabled
              ? status.federation_state ?? "enabled"
              : "not configured"}
          </span>
        </div>
      </div>
      {status.notes.map((n) => (
        <p key={n} className="text-[11px] text-slate-500">
          {n}
        </p>
      ))}
    </div>
  );
}
