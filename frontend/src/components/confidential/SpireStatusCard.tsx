// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Fingerprint } from "lucide-react";
import type { SpireStatus } from "@/types";

interface Props {
  status: SpireStatus | null;
}

export default function SpireStatusCard({ status }: Props) {
  if (!status) return null;

  return (
    <div
      className="rounded-lg p-4 space-y-2"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-cyan) 25%, transparent)",
        background: "color-mix(in srgb, var(--ed-cyan) 6%, transparent)",
      }}
    >
      <h3 className="text-sm font-semibold text-[var(--ed-cyan)] flex items-center gap-2">
        <Fingerprint className="h-4 w-4" />
        SPIRE / SPIFFE
      </h3>
      <div className="text-xs space-y-1">
        <div className="flex justify-between">
          <span className="text-[var(--ed-ink-secondary)]">Enabled</span>
          <span className={status.enabled ? "text-[var(--ed-success)]" : "text-[var(--ed-ink-tertiary)]"}>
            {status.enabled ? "yes" : "no"}
          </span>
        </div>
        <div className="flex justify-between">
          <span className="text-[var(--ed-ink-secondary)]">Agent</span>
          <span className={status.agent_reachable ? "text-[var(--ed-success)]" : "text-[var(--ed-warning)]"}>
            {status.agent_reachable ? "reachable" : "missing"}
          </span>
        </div>
        <div className="flex justify-between">
          <span className="text-[var(--ed-ink-secondary)]">Trust domain</span>
          <span className="text-[var(--ed-ink)] font-mono">{status.trust_domain}</span>
        </div>
        <div className="flex justify-between">
          <span className="text-[var(--ed-ink-secondary)]">Federation</span>
          <span
            className={
              status.federation_ready
                ? "text-[var(--ed-success)]"
                : status.federation_enabled
                  ? "text-[var(--ed-warning)]"
                  : "text-[var(--ed-ink-tertiary)]"
            }
          >
            {status.federation_enabled
              ? status.federation_state ?? "enabled"
              : "not configured"}
          </span>
        </div>
        {status.federation_peers && status.federation_peers.length > 0 && (
          <div className="flex justify-between gap-2">
            <span className="text-[var(--ed-ink-secondary)] shrink-0">Peers</span>
            <span className="text-[var(--ed-ink)] font-mono text-right truncate">
              {status.federation_peers.join(", ")}
            </span>
          </div>
        )}
        {status.federation_bundle_valid != null && status.federation_enabled && (
          <div className="flex justify-between">
            <span className="text-[var(--ed-ink-secondary)]">Trust bundle</span>
            <span className={status.federation_bundle_valid ? "text-[var(--ed-success)]" : "text-[var(--ed-warning)]"}>
              {status.federation_bundle_valid ? "valid PEM" : "missing or invalid"}
            </span>
          </div>
        )}
      </div>
      {(status.notes ?? []).map((n) => (
        <p key={n} className="text-[11px] text-[var(--ed-ink-tertiary)]">
          {n}
        </p>
      ))}
    </div>
  );
}
