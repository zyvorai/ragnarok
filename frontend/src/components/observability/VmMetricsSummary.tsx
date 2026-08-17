// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Activity } from "lucide-react";
import { getVmMetrics, getVms } from "@/services/api";
import type { VirtualMachine, VmMetrics } from "@/types";
import LoadingSpinner from "@/components/ui/LoadingSpinner";

function formatBytes(n: number): string {
  if (n >= 1e9) return `${(n / 1e9).toFixed(1)} GB`;
  if (n >= 1e6) return `${(n / 1e6).toFixed(1)} MB`;
  if (n >= 1e3) return `${(n / 1e3).toFixed(1)} KB`;
  return `${n} B`;
}

export default function VmMetricsSummary() {
  const [vms, setVms] = useState<VirtualMachine[]>([]);
  const [selected, setSelected] = useState("");
  const [metrics, setMetrics] = useState<VmMetrics | null>(null);
  const [loading, setLoading] = useState(true);
  const [metricsLoading, setMetricsLoading] = useState(false);

  useEffect(() => {
    getVms({ per_page: 100 })
      .then((res) => {
        const list = res.items;
        setVms(list);
        if (list.length > 0 && !selected) setSelected(list[0].name);
      })
      .catch(() => setVms([]))
      .finally(() => setLoading(false));
    // Mount-once fetch; `selected` is only read to seed an initial default, not re-triggered by it.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const loadMetrics = useCallback(async () => {
    if (!selected) return;
    setMetricsLoading(true);
    try {
      setMetrics(await getVmMetrics(selected));
    } catch {
      setMetrics(null);
    } finally {
      setMetricsLoading(false);
    }
  }, [selected]);

  useEffect(() => {
    void loadMetrics();
  }, [loadMetrics]);

  if (loading) {
    return <LoadingSpinner message="Loading VMs…" />;
  }

  if (vms.length === 0) {
    return (
      <p className="text-sm text-slate-400">No VMs available for per-VM metrics.</p>
    );
  }

  return (
    <div className="dash-card space-y-4 rounded-xl p-5">
      <h3 className="text-white text-sm font-semibold flex items-center gap-2">
        <Activity className="h-4 w-4 text-primary-400" />
        Per-VM metrics
      </h3>
      <select
        value={selected}
        onChange={(e) => setSelected(e.target.value)}
        className="w-full max-w-md input-field text-sm"
        aria-label="Select VM for metrics"
      >
        {vms.map((vm) => (
          <option key={vm.name} value={vm.name}>
            {vm.name} ({vm.namespace})
          </option>
        ))}
      </select>
      {metricsLoading && !metrics ? (
        <LoadingSpinner message="Loading metrics…" />
      ) : metrics ? (
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4 text-sm">
          <div className="rounded-lg border border-primary-700/20 bg-slate-900/40 p-3">
            <p className="text-slate-400">CPU</p>
            <p className="text-white font-medium">{metrics.cpu_usage_percent.toFixed(1)}%</p>
          </div>
          <div className="rounded-lg border border-primary-700/20 bg-slate-900/40 p-3">
            <p className="text-slate-400">Memory</p>
            <p className="text-white font-medium">
              {formatBytes(metrics.memory_usage_bytes)} / {formatBytes(metrics.memory_total_bytes)}
            </p>
          </div>
          <div className="rounded-lg border border-primary-700/20 bg-slate-900/40 p-3">
            <p className="text-slate-400">Disk I/O</p>
            <p className="text-white font-medium">
              R {formatBytes(metrics.disk_read_bytes)} · W {formatBytes(metrics.disk_write_bytes)}
            </p>
          </div>
          <div className="rounded-lg border border-primary-700/20 bg-slate-900/40 p-3">
            <p className="text-slate-400">Network</p>
            <p className="text-white font-medium">
              RX {formatBytes(metrics.network_rx_bytes)} · TX {formatBytes(metrics.network_tx_bytes)}
            </p>
          </div>
          {metrics.is_estimated && (
            <p className="sm:col-span-2 lg:col-span-4 text-xs text-amber-400/90">
              Metrics are estimated (Prometheus unavailable).
            </p>
          )}
        </div>
      ) : (
        <p className="text-sm text-slate-400">Could not load metrics for this VM.</p>
      )}
    </div>
  );
}
