// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { ExternalLink, Link2 } from "lucide-react";
import { getCompositeStatus } from "@/services/api";
import type { CompositeStatus } from "@/types";

interface Props {
  className?: string;
  compact?: boolean;
}

export default function CompositeModeBanner({ className = "", compact = false }: Props) {
  const [status, setStatus] = useState<CompositeStatus | null>(null);

  useEffect(() => {
    getCompositeStatus()
      .then(setStatus)
      .catch(() => setStatus(null));
  }, []);

  if (!status?.aether_url_configured) {
    return null;
  }

  const reachable = status.aether_reachable;
  const dashboardUrl = status.aether_dashboard_url;

  return (
    <div
      className={`rounded-lg border px-3 py-2 text-sm flex flex-wrap items-center gap-2 ${
        reachable
          ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-100"
          : "border-amber-500/30 bg-amber-500/10 text-amber-100"
      } ${className}`}
    >
      <Link2 className="h-4 w-4 shrink-0" />
      <span>
        {compact ? "Composite" : "Composite mode"} — Aether trust fabric{" "}
        {reachable ? "connected" : "configured (unreachable)"}
      </span>
      {status.sovereign.offline_attestation && (
        <span className="text-xs px-2 py-0.5 rounded bg-surface-100/50 border border-white/10">
          Sovereign / offline attestation
        </span>
      )}
      {dashboardUrl && (
        <a
          href={dashboardUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-flex items-center gap-1 text-xs underline hover:no-underline ml-auto"
        >
          Aether dashboard
          <ExternalLink className="h-3 w-3" />
        </a>
      )}
    </div>
  );
}
