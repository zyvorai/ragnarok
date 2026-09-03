// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { RuntimePoolEntry } from "@/types";

interface Props {
  pools: RuntimePoolEntry[];
  loading?: boolean;
}

export default function RuntimePoolsCard({ pools, loading }: Props) {
  return (
    <div className="card-surface p-4">
      <h2 className="text-white text-sm font-semibold mb-3">Runtime pools</h2>
      {loading && <p className="text-slate-500 text-sm">Loading pools…</p>}
      {!loading && pools.length === 0 && (
        <p className="text-slate-500 text-sm">No runtime pools discovered.</p>
      )}
      <div className="space-y-3">
        {pools.map((p) => (
          <div
            key={p.spec.name}
            className="card-surface p-3"
          >
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <div className="text-white text-sm font-medium">{p.spec.displayName}</div>
                <div className="text-slate-500 text-xs mt-0.5">
                  {p.spec.name}
                  {p.source === "crd" && (
                    <span className="ml-2 text-[var(--ed-cyan)]">operator</span>
                  )}
                </div>
              </div>
              <span
                className="text-[10px] uppercase px-2 py-0.5 rounded"
                style={
                  p.status.phase === "Ready"
                    ? { color: "var(--ed-success)", background: "color-mix(in srgb, var(--ed-success) 18%, transparent)" }
                    : p.status.phase === "Degraded"
                      ? { color: "var(--ed-warning)", background: "color-mix(in srgb, var(--ed-warning) 18%, transparent)" }
                      : { color: "var(--ed-ink-tertiary)", background: "color-mix(in srgb, var(--ed-ink-tertiary) 12%, transparent)" }
                }
              >
                {p.status.phase}
              </span>
            </div>
            <div className="flex flex-wrap gap-2 mt-2 text-[10px] uppercase tracking-wide">
              <span className="text-primary-300">{p.spec.tee}</span>
              <span className="text-slate-400">{p.spec.runtimeClass}</span>
              {p.spec.gpu && <span className="text-[var(--ed-violet)]">gpu</span>}
            </div>
            <p className="text-slate-500 text-xs mt-2">
              {p.status.readyNodes}/{p.status.nodeCount} nodes ready
              {p.status.message && ` · ${p.status.message}`}
              {p.spec.securityProfiles.length > 0 &&
                ` · profiles: ${p.spec.securityProfiles.join(", ")}`}
            </p>
          </div>
        ))}
      </div>
    </div>
  );
}
