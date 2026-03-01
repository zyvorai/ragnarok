import { useState, useEffect, useCallback } from "react";
import { RefreshCw, AlertTriangle } from "lucide-react";
import { getClusterMetrics, getVms, getVmMetrics } from "@/services/api";
import MetricsChart from "@/components/MetricsChart";
import { usePolling } from "@/hooks/usePolling";
import type { ClusterMetrics, VirtualMachine, VmMetrics } from "@/types";

export default function Metrics() {
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const [vms, setVms] = useState<VirtualMachine[]>([]);
  const [selectedVm, setSelectedVm] = useState<string>("");
  const [vmMetrics, setVmMetrics] = useState<VmMetrics | null>(null);
  const [chartData, setChartData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchData = useCallback(async () => {
    try {
      setError(null);
      const [clusterRes, vmRes] = await Promise.allSettled([
        getClusterMetrics(),
        getVms(),
      ]);
      if (clusterRes.status === "fulfilled") setMetrics(clusterRes.value);
      if (vmRes.status === "fulfilled") {
        setVms(vmRes.value.vms);
        // Only auto-select first VM if none selected yet
        setSelectedVm((prev) =>
          !prev && vmRes.value.vms.length > 0 ? vmRes.value.vms[0].id : prev,
        );
      }
    } catch {
      setError("Failed to load metrics");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  // Auto-refresh every 15 seconds, pausing when tab is hidden
  usePolling(fetchData, 15000);

  // Reset chart data when VM selection changes
  useEffect(() => {
    setChartData([]);
    setVmMetrics(null);
  }, [selectedVm]);

  // Load per-VM metrics with tab-aware polling
  const loadVmMetrics = useCallback(async () => {
    if (!selectedVm) return;
    try {
      const m = await getVmMetrics(selectedVm);
      setVmMetrics(m);
      const now = new Date();
      const point = {
        timestamp: now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
        cpu: m.cpu_usage_percent,
        memory: m.memory_total_bytes > 0
          ? (m.memory_usage_bytes / m.memory_total_bytes) * 100
          : 0,
      };
      setChartData((prev) => [...prev.slice(-11), point]);
    } catch {
      setVmMetrics(null);
    }
  }, [selectedVm]);

  useEffect(() => {
    loadVmMetrics();
  }, [loadVmMetrics]);

  usePolling(loadVmMetrics, 15000, !!selectedVm);

  const formatBytes = (bytes: number) => {
    if (bytes >= 1_073_741_824) return `${(bytes / 1_073_741_824).toFixed(1)} GB`;
    if (bytes >= 1_048_576) return `${(bytes / 1_048_576).toFixed(0)} MB`;
    return `${(bytes / 1024).toFixed(0)} KB`;
  };

  if (loading) {
    return (
      <div className="text-white flex items-center gap-2" role="status">
        <RefreshCw className="h-5 w-5 animate-spin" />
        Loading metrics...
      </div>
    );
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Cluster Metrics</h2>
        <button
          onClick={fetchData}
          className="px-4 py-2 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition-colors"
          aria-label="Refresh metrics"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && (
        <div
          className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
          role="alert"
        >
          {error}
        </div>
      )}

      {(metrics?.is_estimated || vmMetrics?.is_estimated) && (
        <div className="flex items-center gap-2 mb-4 px-4 py-2 bg-yellow-500/10 border border-yellow-500/30 rounded-lg text-yellow-400 text-sm">
          <AlertTriangle className="h-4 w-4 flex-shrink-0" />
          Prometheus is unreachable. Showing estimated values.
        </div>
      )}

      {metrics && (
        <div className="space-y-6">
          {/* Cluster stats */}
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <p className="text-slate-400 text-sm mb-1">Total VMs</p>
              <p className="text-3xl font-bold text-white">{metrics.total_vms}</p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.running_vms} running
              </p>
            </div>
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <p className="text-slate-400 text-sm mb-1">CPU Cores</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_cpu_cores}
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.cpu_usage_percent.toFixed(1)}% utilized
              </p>
            </div>
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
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
          <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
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
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <div className="flex items-center justify-between mb-4">
                <label htmlFor="vm-metrics-select" className="text-lg font-semibold text-white">VM Metrics</label>
                <select
                  id="vm-metrics-select"
                  value={selectedVm}
                  onChange={(e) => setSelectedVm(e.target.value)}
                  className="px-3 py-1.5 bg-slate-700 border border-slate-600 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500"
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
      <div className="w-full bg-slate-700 rounded-full h-3">
        <div
          className={`h-3 rounded-full ${value > 80 ? "bg-red-500" : value > 60 ? "bg-yellow-500" : "bg-green-500"}`}
          style={{ width: `${Math.min(value, 100)}%` }}
        />
      </div>
    </div>
  );
}

function MiniStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="bg-slate-700/50 rounded p-3">
      <p className="text-slate-400 text-xs mb-1">{label}</p>
      <p className="text-white text-sm font-medium">{value}</p>
    </div>
  );
}
