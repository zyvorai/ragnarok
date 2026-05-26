// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback, useRef } from "react";
import { RefreshCw } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { getClusterMetrics, getVmMetrics } from "@/services/api";
import MetricsChart from "@/components/MetricsChart";
import ErrorAlert from "@/components/ui/ErrorAlert";
import EstimatedWarning from "@/components/ui/EstimatedWarning";
import PrometheusHint from "@/components/observability/PrometheusHint";
import { usePolling } from "@/hooks/usePolling";
import { useVmStore } from "@/stores/vm";
import { formatBytes, MAX_CHART_POINTS } from "@/utils/format";
import type { ClusterMetrics, VmMetrics } from "@/types";

export default function Metrics() {
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const { vms, fetchVms } = useVmStore();
  const [selectedVm, setSelectedVm] = useState<string>("");
  const [vmMetrics, setVmMetrics] = useState<VmMetrics | null>(null);
  const [chartData, setChartData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const selectedVmRef = useRef(selectedVm);
  useEffect(() => {
    selectedVmRef.current = selectedVm;
  }, [selectedVm]);

  const fetchData = useCallback(async () => {
    const [clusterRes] = await Promise.allSettled([
      getClusterMetrics(),
      fetchVms(),
    ]);
    if (clusterRes.status === "fulfilled") {
      setMetrics(clusterRes.value);
      setError(null);
    } else {
      setError("Failed to load metrics");
    }
    setLoading(false);
  }, [fetchVms]);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  // Auto-select first VM when VMs load
  useEffect(() => {
    if (!selectedVm && vms.length > 0) {
      setSelectedVm(vms[0].id);
    }
  }, [vms, selectedVm]);

  // Auto-refresh cluster metrics every 30 seconds (VM metrics have their own 15s poll)
  usePolling(fetchData, 30000);

  // Reset chart data when VM selection changes
  useEffect(() => {
    setChartData([]);
    setVmMetrics(null);
  }, [selectedVm]);

  // Load per-VM metrics with tab-aware polling
  const loadVmMetrics = useCallback(async () => {
    if (!selectedVm) return;
    const currentVm = selectedVm;
    try {
      const m = await getVmMetrics(currentVm);
      // Guard: only update if still viewing the same VM
      if (currentVm !== selectedVmRef.current) return;
      setVmMetrics(m);
      const now = new Date();
      const point = {
        timestamp: now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
        cpu: m.cpu_usage_percent,
        memory: m.memory_total_bytes > 0
          ? (m.memory_usage_bytes / m.memory_total_bytes) * 100
          : 0,
      };
      setChartData((prev) => [...prev.slice(-(MAX_CHART_POINTS - 1)), point]);
    } catch {
      setVmMetrics(null);
    }
  }, [selectedVm]);

  useEffect(() => {
    loadVmMetrics();
  }, [loadVmMetrics]);

  usePolling(loadVmMetrics, 15000, !!selectedVm);


  if (loading) {
    return <LoadingSpinner message="Loading metrics..." />;
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Cluster Metrics</h2>
        <button
          onClick={fetchData}
          className="px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 transition-colors"
          aria-label="Refresh metrics"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && (
        <>
          <ErrorAlert message={error} />
          <div className="mb-4">
            <PrometheusHint />
          </div>
        </>
      )}

      {(metrics?.is_estimated || vmMetrics?.is_estimated) && <EstimatedWarning />}

      {metrics && (
        <div className="space-y-6">
          {/* Cluster stats */}
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
              <p className="text-slate-400 text-sm mb-1">Total VMs</p>
              <p className="text-3xl font-bold text-white">{metrics.total_vms}</p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.running_vms} running
              </p>
            </div>
            <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
              <p className="text-slate-400 text-sm mb-1">CPU Cores</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_cpu_cores}
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.cpu_usage_percent.toFixed(1)}% utilized
              </p>
            </div>
            <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
              <p className="text-slate-400 text-sm mb-1">Memory</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_memory_gb} GB
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.memory_usage_percent.toFixed(1)}% utilized
              </p>
            </div>
          </div>

          {/* Cluster utilization bars */}
          <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
            <h3 className="text-lg font-semibold text-white mb-4">
              Cluster Utilization
            </h3>
            <div className="space-y-4">
              <UtilBar label="CPU" value={metrics.cpu_usage_percent} />
              <UtilBar label="Memory" value={metrics.memory_usage_percent} />
            </div>
          </div>

          {/* Per-VM Metrics */}
          {vms.length > 0 && (
            <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
              <div className="flex items-center justify-between mb-4">
                <label htmlFor="vm-metrics-select" className="text-lg font-semibold text-white">VM Metrics</label>
                <select
                  id="vm-metrics-select"
                  value={selectedVm}
                  onChange={(e) => setSelectedVm(e.target.value)}
                  className="px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50"
                >
                  {vms.map((vm) => (
                    <option key={vm.id} value={vm.id}>
                      {vm.name}
                    </option>
                  ))}
                </select>
              </div>

              {vmMetrics && (
                <div className="space-y-4">
                  <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                    <MiniStat
                      label="CPU"
                      value={`${vmMetrics.cpu_usage_percent.toFixed(1)}%`}
                    />
                    <MiniStat
                      label="Memory"
                      value={`${formatBytes(vmMetrics.memory_usage_bytes)} / ${formatBytes(vmMetrics.memory_total_bytes)}`}
                    />
                    <MiniStat
                      label="Disk I/O"
                      value={`R: ${formatBytes(vmMetrics.disk_read_bytes)} W: ${formatBytes(vmMetrics.disk_write_bytes)}`}
                    />
                    <MiniStat
                      label="Network"
                      value={`RX: ${formatBytes(vmMetrics.network_rx_bytes)} TX: ${formatBytes(vmMetrics.network_tx_bytes)}`}
                    />
                  </div>

                  {chartData.length > 0 && (
                    <MetricsChart
                      data={chartData}
                      title={`${vms.find((v) => v.id === selectedVm)?.name || selectedVm} - CPU & Memory`}
                    />
                  )}
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function UtilBar({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <div className="flex justify-between text-sm mb-1">
        <span className="text-slate-400">{label} Usage</span>
        <span className="text-white">{value.toFixed(1)}%</span>
      </div>
      <div className="w-full bg-surface-50 rounded-full h-3">
        <div
          className={`h-3 rounded-full ${value > 80 ? "bg-danger" : value > 60 ? "bg-warning" : "bg-success"}`}
          style={{ width: `${Math.min(value, 100)}%` }}
        />
      </div>
    </div>
  );
}

function MiniStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="bg-surface-50 rounded p-3">
      <p className="text-slate-400 text-xs mb-1">{label}</p>
      <p className="text-white text-sm font-medium">{value}</p>
    </div>
  );
}
