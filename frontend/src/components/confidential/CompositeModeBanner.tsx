// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { ExternalLink, Link2 } from "lucide-react";
import type { CompositeStatus } from "@/types";

interface Props {
  status: CompositeStatus | null;
  className?: string;
  compact?: boolean;
}

export default function CompositeModeBanner({ status, className = "", compact = false }: Props) {
  if (!status?.axiom_url_configured) {
    return null;
  }

  const reachable = status.axiom_reachable;
  const dashboardUrl = status.axiom_dashboard_url;

  const tone = reachable ? "var(--ed-success)" : "var(--ed-warning)";

  return (
    <div
      className={`rounded-lg border px-3 py-2 text-sm flex flex-wrap items-center gap-2 ${className}`}
      style={{
        borderColor: `color-mix(in srgb, ${tone} 30%, transparent)`,
        background: `color-mix(in srgb, ${tone} 10%, transparent)`,
        color: "var(--ed-ink)",
      }}
    >
      <Link2 className="h-4 w-4 shrink-0" />
      <span>
        {compact ? "Composite" : "Composite mode"} — Axiom trust fabric{" "}
        {reachable ? "connected" : "configured (unreachable)"}
      </span>
      {status.sovereign.offline_attestation && (
        <span
          className="text-xs px-2 py-0.5 rounded"
          style={{ border: "1px solid var(--ed-border)", background: "color-mix(in srgb, var(--ed-ink) 6%, transparent)" }}
        >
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
          Axiom dashboard
          <ExternalLink className="h-3 w-3" />
        </a>
      )}
    </div>
  );
}
