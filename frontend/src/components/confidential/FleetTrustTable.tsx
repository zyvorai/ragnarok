// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import type { NetworkTrustScore } from "@/types";
import TrustRiskBadge, { compositeToRisk } from "@/components/confidential/TrustRiskBadge";

function TrustBar({ label, value }: { label: string; value: number }) {
  const pct = Math.round(value * 100);
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs text-slate-400">
        <span>{label}</span>
        <span>{pct}%</span>
      </div>
      <div className="h-1.5 rounded-full bg-slate-700/50 overflow-hidden">
        <div
          className="h-full rounded-full"
          style={{
            width: `${pct}%`,
            background: pct >= 80 ? "var(--ed-success)" : pct >= 50 ? "var(--ed-warning)" : "var(--ed-danger)",
          }}
        />
      </div>
    </div>
  );
}

interface Props {
  scores: NetworkTrustScore[];
  search: string;
}

export default function FleetTrustTable({ scores, search }: Props) {
  const filtered = scores.filter((row) =>
    row.workload.toLowerCase().includes(search.toLowerCase()),
  );

  if (filtered.length === 0) {
    return (
      <p className="text-sm text-slate-500 py-6 text-center">
        No confidential workloads in fleet. Enable confidential on VM create.
      </p>
    );
  }

  return (
    <div className="space-y-3 max-h-[28rem] overflow-auto">
      {filtered.map((row) => (
        <Link
          key={row.workload}
          to={`/vms/${encodeURIComponent(row.workload)}`}
          className="block p-3 rounded-lg border border-primary-700/25 hover:border-primary-500/40 card-surface table-row-hover transition-colors"
        >
          <div className="flex items-center justify-between mb-2 gap-2">
            <span className="font-medium text-white">{row.workload}</span>
            <TrustRiskBadge
              compact
              level={
                row.risk_level ??
                compositeToRisk(row.composite, row.attestation_score).level
              }
              summary={
                row.risk_summary ??
                compositeToRisk(row.composite, row.attestation_score).summary
              }
            />
            <span
              className="text-xs px-2 py-0.5 rounded hidden sm:inline"
              style={{
                color:
                  row.composite >= 0.8
                    ? "var(--ed-success)"
                    : row.composite >= 0.5
                      ? "var(--ed-warning)"
                      : "var(--ed-danger)",
                background:
                  row.composite >= 0.8
                    ? "color-mix(in srgb, var(--ed-success) 18%, transparent)"
                    : row.composite >= 0.5
                      ? "color-mix(in srgb, var(--ed-warning) 18%, transparent)"
                      : "color-mix(in srgb, var(--ed-danger) 18%, transparent)",
              }}
            >
              {Math.round(row.composite * 100)}% trust
            </span>
          </div>
          <TrustBar label="Attestation" value={row.attestation_score} />
          <TrustBar label="Network policy" value={row.network_policy_score} />
          <TrustBar label="Firmware exposure" value={row.firmware_exposure_score} />
          {row.side_channel_score != null && (
            <TrustBar label="Side-channel defense" value={row.side_channel_score} />
          )}
          {row.spiffe_id && (
            <p className="text-[10px] text-slate-500 font-mono truncate mt-1" title={row.spiffe_id}>
              SPIFFE: {row.spiffe_id}
            </p>
          )}
        </Link>
      ))}
    </div>
  );
}
