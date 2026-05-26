// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ClusterMetrics } from "@/types";

function UtilBar({ label, value }: { label: string; value: number }) {
  const pct = Math.min(100, Math.max(0, value));
  return (
    <div>
      <div className="flex justify-between text-xs text-slate-400 mb-1">
        <span>{label}</span>
        <span>{pct.toFixed(1)}%</span>
      </div>
      <div className="h-2 bg-surface-200 rounded-full overflow-hidden">
        <div
          className="h-full bg-primary-500 rounded-full transition-all"
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}

/** Built-in cluster metrics summary (Track 3 M2). */
export default function ClusterMetricsCards({ metrics }: { metrics: ClusterMetrics }) {
  return (
    <section className="space-y-4" data-testid="cluster-metrics-cards">
      <h3 className="text-sm font-semibold text-white">Cluster capacity</h3>
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          <p className="text-xs text-slate-500">Virtual machines</p>
          <p className="text-2xl font-bold text-white">{metrics.total_vms}</p>
          <p className="text-xs text-slate-400 mt-1">{metrics.running_vms} running</p>
        </div>
        <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          <p className="text-xs text-slate-500">CPU cores</p>
          <p className="text-2xl font-bold text-white">{metrics.total_cpu_cores}</p>
          <p className="text-xs text-slate-400 mt-1">{metrics.cpu_usage_percent.toFixed(1)}% used</p>
        </div>
        <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          <p className="text-xs text-slate-500">Memory</p>
          <p className="text-2xl font-bold text-white">{metrics.total_memory_gb} GB</p>
          <p className="text-xs text-slate-400 mt-1">{metrics.memory_usage_percent.toFixed(1)}% used</p>
        </div>
      </div>
      <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4 space-y-3">
        <UtilBar label="CPU utilization" value={metrics.cpu_usage_percent} />
        <UtilBar label="Memory utilization" value={metrics.memory_usage_percent} />
      </div>
      {metrics.is_estimated ? (
        <p className="text-[10px] text-amber-500/90">Metrics are estimated from cluster aggregates.</p>
      ) : null}
    </section>
  );
}
