// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { TeeCapabilities } from "@/types";

interface Props {
  caps: TeeCapabilities | null;
}

function BoolBadge({ ok, label }: { ok: boolean; label: string }) {
  return (
    <div className="flex justify-between text-sm">
      <span className="text-slate-400">{label}</span>
      <span className={ok ? "text-emerald-400" : "text-slate-500"}>{ok ? "yes" : "no"}</span>
    </div>
  );
}

export default function TeeInventoryCard({ caps }: Props) {
  const host = caps?.host;
  const cluster = caps?.clusters?.[0];

  return (
    <div className="rounded-lg border border-primary-700/25 bg-surface-100 p-4 space-y-4">
      <h3 className="text-sm font-semibold text-white uppercase tracking-wide">Host TEE</h3>
      <div className="space-y-2">
        <BoolBadge ok={!!host?.sev_device} label="SEV device" />
        <BoolBadge ok={!!host?.sev_snp} label="SEV-SNP" />
        <BoolBadge ok={!!host?.tdx} label="Intel TDX" />
      </div>
      {host?.notes?.length ? (
        <ul className="text-xs text-slate-500 space-y-1">
          {host.notes.map((n) => (
            <li key={n}>{n}</li>
          ))}
        </ul>
      ) : null}
      {cluster && (
        <div className="border-t border-primary-700/20 pt-3">
          <h4 className="text-xs font-medium text-slate-400 mb-2">
            Cluster {cluster.cluster}
          </h4>
          <p className="text-sm text-slate-300">
            {cluster.nodes_with_snp} SNP · {cluster.nodes_with_tdx} TDX ·{" "}
            {cluster.total_nodes} nodes
          </p>
          {cluster.labels.length > 0 && (
            <ul className="mt-2 text-xs text-slate-500 max-h-24 overflow-auto">
              {cluster.labels.map((l) => (
                <li key={l}>{l}</li>
              ))}
            </ul>
          )}
        </div>
      )}
      {caps?.supported_runtime_classes && caps.supported_runtime_classes.length > 0 && (
        <div className="border-t border-primary-700/20 pt-3">
          <h4 className="text-xs font-medium text-slate-400 mb-2">Kata runtime classes</h4>
          <div className="flex flex-wrap gap-1">
            {caps.supported_runtime_classes.map((rc) => (
              <span
                key={rc}
                className="text-[11px] px-2 py-0.5 rounded bg-surface-50 border border-primary-700/20 text-slate-400 font-mono"
              >
                {rc}
              </span>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
