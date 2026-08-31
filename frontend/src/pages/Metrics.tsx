// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback, useRef } from "react";
import { BarChart3, Cpu, MemoryStick, Server } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { SkeletonPage } from "@/components/ui/Skeleton";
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
    if (!selectedVm && vms.length > 0) {
      setSelectedVm(vms[0].id);
    }
  }, [vms, selectedVm]);

  // usePolling already fetches immediately on mount -- no separate effect needed.
  usePolling(fetchData, 30000);

  useEffect(() => {
    setChartData([]);
    setVmMetrics(null);
  }, [selectedVm]);

  const loadVmMetrics = useCallback(async () => {
    if (!selectedVm) return;
    const currentVm = selectedVm;
    try {
      const m = await getVmMetrics(currentVm);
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

  // usePolling already fetches immediately once enabled (selectedVm set) -- no
  // separate effect needed.
  usePolling(loadVmMetrics, 15000, !!selectedVm);

  if (loading) {
    return (
      <EditorialPage>
        <SkeletonPage />
      </EditorialPage>
    );
  }

  const selectedVmName = vms.find((v) => v.id === selectedVm)?.name || selectedVm;

  return (
    <EditorialPage>
      <PageHeader
        title="Cluster Metrics"
        subtitle="Cluster-wide CPU, memory, and per-VM utilization"
        icon={<BarChart3 className="h-7 w-7" />}
        onRefresh={fetchData}
        refreshing={loading}
      />

      {error && (
        <>
          <ErrorAlert message={error} />
          <PrometheusHint />
        </>
      )}

      {(metrics?.is_estimated || vmMetrics?.is_estimated) && <EstimatedWarning />}

      {metrics && (
        <>
          <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <StatTile
              label="Total VMs"
              value={metrics.total_vms}
              hint={`${metrics.running_vms} running`}
              icon={Server}
              tone="info"
            />
            <StatTile
              label="CPU cores"
              value={metrics.total_cpu_cores}
              hint={`${metrics.cpu_usage_percent.toFixed(1)}% utilized`}
              icon={Cpu}
              tone={metrics.cpu_usage_percent > 80 ? "warning" : "default"}
            />
            <StatTile
              label="Memory"
              value={`${metrics.total_memory_gb} GB`}
              hint={`${metrics.memory_usage_percent.toFixed(1)}% utilized`}
              icon={MemoryStick}
              tone={metrics.memory_usage_percent > 80 ? "warning" : "default"}
            />
            <StatTile
              label="Data source"
              value={metrics.is_estimated ? "Estimated" : "Live"}
              hint={metrics.is_estimated ? "Prometheus may be unavailable" : "Prometheus-backed"}
              icon={BarChart3}
              tone={metrics.is_estimated ? "warning" : "success"}
            />
          </div>

          <SectionCard
            title="Cluster utilization"
            description="Aggregate CPU and memory pressure across the fleet."
            icon={<BarChart3 className="h-4 w-4" />}
          >
            <div className="space-y-4">
              <UtilBar label="CPU" value={metrics.cpu_usage_percent} />
              <UtilBar label="Memory" value={metrics.memory_usage_percent} />
            </div>
          </SectionCard>

          {vms.length > 0 && (
            <SectionCard
              title="Per-VM metrics"
              description="Live utilization for a selected virtual machine."
              icon={<Server className="h-4 w-4" />}
              actions={
                <select
                  id="vm-metrics-select"
                  value={selectedVm}
                  onChange={(e) => setSelectedVm(e.target.value)}
                  className="input-field text-sm"
                  aria-label="Select VM"
                >
                  {vms.map((vm) => (
                    <option key={vm.id} value={vm.id}>
                      {vm.name}
                    </option>
                  ))}
                </select>
              }
            >
              {vmMetrics ? (
                <div className="space-y-4">
                  <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
                    <MiniStat label="CPU" value={`${vmMetrics.cpu_usage_percent.toFixed(1)}%`} />
                    <MiniStat
                      label="Memory"
                      value={`${formatBytes(vmMetrics.memory_usage_bytes)} / ${formatBytes(vmMetrics.memory_total_bytes)}`}
                    />
                    <MiniStat
                      label="Disk I/O"
                      value={`R ${formatBytes(vmMetrics.disk_read_bytes)} · W ${formatBytes(vmMetrics.disk_write_bytes)}`}
                    />
                    <MiniStat
                      label="Network"
                      value={`RX ${formatBytes(vmMetrics.network_rx_bytes)} · TX ${formatBytes(vmMetrics.network_tx_bytes)}`}
                    />
                  </div>

                  {chartData.length > 0 && (
                    <MetricsChart
                      data={chartData}
                      title={`${selectedVmName} — CPU & memory`}
                    />
                  )}
                </div>
              ) : (
                <p className="text-sm text-[var(--ed-ink-secondary)]">Loading VM metrics…</p>
              )}
            </SectionCard>
          )}
        </>
      )}
    </EditorialPage>
  );
}

function UtilBar({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <div className="mb-1 flex justify-between text-sm">
        <span className="text-slate-400">{label} usage</span>
        <span className="text-white">{value.toFixed(1)}%</span>
      </div>
      <div className="h-3 w-full rounded-full bg-slate-700/50">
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
    <div className="rounded-lg border border-primary-700/20 bg-slate-900/40 p-3">
      <p className="mb-1 text-xs text-slate-400">{label}</p>
      <p className="text-sm font-medium text-white">{value}</p>
    </div>
  );
}
