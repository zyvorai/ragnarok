// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { SovereignConfig } from "@/types";

interface Props {
  sovereign: SovereignConfig | null;
}

export default function SovereignStatusCard({ sovereign }: Props) {
  if (!sovereign) return null;

  const active =
    sovereign.air_gap_active ||
    sovereign.offline_attestation ||
    sovereign.region_lock ||
    sovereign.byok_signing_key;

  if (!active) {
    return (
      <div className="card-surface p-4">
        <h3 className="text-sm font-semibold text-white mb-2">Sovereign mode</h3>
        <p className="text-sm text-slate-500">Standard deployment — no sovereign locks active.</p>
      </div>
    );
  }

  return (
    <div
      className="rounded-lg p-4 space-y-2"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-violet) 25%, transparent)",
        background: "color-mix(in srgb, var(--ed-violet) 6%, transparent)",
      }}
    >
      <h3 className="text-sm font-semibold text-[var(--ed-violet)]">Sovereign mode</h3>
      <div className="flex flex-wrap gap-2 text-xs">
        {sovereign.offline_attestation && (
          <span className="px-2 py-1 rounded card-surface text-slate-300">
            Offline attestation
          </span>
        )}
        {sovereign.region_lock && (
          <span className="px-2 py-1 rounded card-surface text-slate-300">
            Region lock: {sovereign.region_lock}
            {sovereign.region_enforcement && " (enforced)"}
          </span>
        )}
        {sovereign.byok_signing_key && (
          <span className="px-2 py-1 rounded card-surface text-slate-300">
            BYOK signing configured
          </span>
        )}
        {sovereign.audit_export_available && (
          <span
            className="px-2 py-1 rounded text-[var(--ed-success)]"
            style={{ border: "1px solid color-mix(in srgb, var(--ed-success) 30%, transparent)", background: "color-mix(in srgb, var(--ed-success) 12%, transparent)" }}
          >
            Audit export ready
          </span>
        )}
        {sovereign.federation_air_gap && (
          <span
            className="px-2 py-1 rounded text-[var(--ed-warning)]"
            style={{ border: "1px solid color-mix(in srgb, var(--ed-warning) 30%, transparent)", background: "color-mix(in srgb, var(--ed-warning) 12%, transparent)" }}
          >
            Air-gap blocks SPIRE federation egress
          </span>
        )}
      </div>
    </div>
  );
}
