// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { Link } from "react-router-dom";
import { Server, RefreshCw, Activity, ArrowRight, Cpu, MemoryStick, Zap, HardDrive, Plus } from "lucide-react";
import EstimatedWarning from "@/components/ui/EstimatedWarning";
import OnboardingBanner from "@/components/OnboardingBanner";
import { getClusterMetrics, getCapacityForecast } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import { useVmStore } from "@/stores/vm";
import { getStatusColor } from "@/utils/vm";
import type { ClusterMetrics, CapacityForecast } from "@/types";

function ResourceGauge({ label, value, max, unit, percentage, colorClass, icon: Icon }: {
  label: string;
  value: string;
  max?: string;
  unit?: string;
  percentage: number;
  colorClass: string;
  icon?: React.ComponentType<{ className?: string }>;
}) {
  const gaugeClass = percentage >= 90 ? "gauge-fill-danger" : percentage >= 70 ? "gauge-fill-warning" : "gauge-fill-green";
  return (
    <div className="glass-card rounded-lg p-4 transition-all hover:scale-[1.01]">
      <div className="flex items-center justify-between mb-2">
        <div className="flex items-center gap-2">
          {Icon && <Icon className={`h-3.5 w-3.5 ${colorClass}`} />}
          <span className="text-xs text-slate-400 uppercase tracking-wider font-medium">{label}</span>
        </div>
        <span className={`text-xs font-mono font-medium ${percentage >= 90 ? 'text-danger' : percentage >= 70 ? 'text-warning' : 'text-slate-500'}`}>
          {percentage.toFixed(1)}%
        </span>
      </div>
      <div className="flex items-baseline gap-1 mb-3">
        <span className={`text-2xl font-bold ${colorClass}`}>{value}</span>
        {max && <span className="text-sm text-slate-500">/ {max}</span>}
        {unit && <span className="text-xs text-slate-500">{unit}</span>}
      </div>
      <div className="w-full h-2 bg-surface-300 rounded-full overflow-hidden">
        <div
          className={`h-full rounded-full transition-all duration-700 ease-out ${gaugeClass}`}
          style={{ width: `${Math.min(percentage, 100)}%` }}
        />
      </div>
    </div>
  );
}

function StatCard({ icon: Icon, label, value, color, bgColor, trend }: {
  icon: React.ComponentType<{ className?: string }>;
  label: string;
  value: number;
  color: string;
  bgColor: string;
  trend?: string;
}) {
  return (
    <div className="glass-card rounded-lg p-4 transition-all hover:scale-[1.02] group">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-3">
          <div className={`p-2.5 rounded-lg ${bgColor} transition-transform group-hover:scale-110`}>
            <Icon className={`h-5 w-5 ${color}`} />
          </div>
          <div>
            <p className={`text-2xl font-bold ${color}`}>{value}</p>
            <p className="text-[10px] text-slate-500 uppercase tracking-widest font-medium">{label}</p>
          </div>
        </div>
        {trend && (
          <span className="text-[10px] text-slate-600 font-mono">{trend}</span>
        )}
      </div>
    </div>
  );
}

export default function Dashboard() {
  const { canWriteVm } = usePermissions();
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const [capacity, setCapacity] = useState<CapacityForecast | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { vms, fetchVms } = useVmStore();
  const recentVms = vms.slice(0, 8);

  const runningCount = vms.filter(v => v.status === "running").length;
  const stoppedCount = vms.filter(v => v.status === "stopped").length;
  const failedCount = vms.filter(v => v.status === "failed").length;

  const loadDashboard = useCallback(async () => {
    const [clusterMetrics, vmResult, capacityResult] = await Promise.allSettled([
      getClusterMetrics(),
      fetchVms(),
      getCapacityForecast(),
    ]);
    if (clusterMetrics.status === "fulfilled") {
      setMetrics(clusterMetrics.value);
    }
    if (capacityResult.status === "fulfilled") {
      setCapacity(capacityResult.value);
    }
    if (clusterMetrics.status === "rejected" && vmResult.status === "rejected") {
      setError("Failed to load dashboard data");
    } else {
      setError(null);
    }
  }, [fetchVms]);

  useEffect(() => {
    loadDashboard();
  }, [loadDashboard]);

  usePolling(loadDashboard, 15000);

  return (
    <div className="animate-fade-in">
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-2xl font-bold text-white flex items-center gap-2">
            Dashboard
          </h2>
          <p className="text-sm text-slate-500 mt-0.5">Cluster overview and VM status</p>
        </div>
        <button
          onClick={loadDashboard}
          className="p-2 text-slate-400 hover:text-primary-400 hover:bg-surface-100 rounded-md transition-colors"
          aria-label="Refresh dashboard"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      <OnboardingBanner />

      {error && <ErrorAlert message={error} />}
      {metrics?.is_estimated && <EstimatedWarning />}

      {/* VM Status Summary Cards */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-3 mb-6">
        <StatCard
          icon={Server}
          label="Total VMs"
          value={vms.length}
          color="text-primary-400"
          bgColor="bg-primary-500/10"
        />
        <StatCard
          icon={Activity}
          label="Running"
          value={runningCount}
          color="text-success"
          bgColor="bg-success/10"
          trend={vms.length > 0 ? `${((runningCount / vms.length) * 100).toFixed(0)}%` : undefined}
        />
        <StatCard
          icon={Server}
          label="Stopped"
          value={stoppedCount}
          color="text-slate-400"
          bgColor="bg-slate-500/10"
        />
        <StatCard
          icon={Zap}
          label="Failed"
          value={failedCount}
          color="text-danger"
          bgColor="bg-danger/10"
        />
      </div>

      {/* Resource Gauges */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-3 mb-6">
        <ResourceGauge
          label="CPU Usage"
          icon={Cpu}
          value={metrics?.cpu_usage_percent?.toFixed(1) ?? "—"}
          unit="%"
          percentage={metrics?.cpu_usage_percent ?? 0}
          colorClass="text-cpu"
        />
        <ResourceGauge
          label="Memory Usage"
          icon={MemoryStick}
          value={metrics?.memory_usage_percent?.toFixed(1) ?? "—"}
          unit="%"
          percentage={metrics?.memory_usage_percent ?? 0}
          colorClass="text-memory"
        />
        <ResourceGauge
          label="CPU Cores"
          icon={Cpu}
          value={metrics?.total_cpu_cores?.toString() ?? "—"}
          unit="cores"
          percentage={metrics?.cpu_usage_percent ?? 0}
          colorClass="text-cpu"
        />
        <ResourceGauge
          label="Total Memory"
          icon={HardDrive}
          value={metrics?.total_memory_gb?.toString() ?? "—"}
          unit="GB"
          percentage={metrics?.memory_usage_percent ?? 0}
          colorClass="text-memory"
        />
      </div>

      {/* Recent VMs */}
      <div className="glass-card rounded-lg overflow-hidden">
        <div className="flex items-center justify-between px-4 py-3 border-b border-primary-700/20">
          <h3 className="text-sm font-semibold text-primary-400 uppercase tracking-wider flex items-center gap-2">
            <Server className="h-3.5 w-3.5" />
            Virtual Machines
          </h3>
          <Link
            to="/vms"
            className="flex items-center gap-1 text-xs text-slate-500 hover:text-primary-400 transition-colors group"
          >
            View all <ArrowRight className="h-3 w-3 group-hover:translate-x-0.5 transition-transform" />
          </Link>
        </div>
        {recentVms.length === 0 ? (
          <div className="p-8 text-center">
            <div className="w-12 h-12 rounded-xl bg-surface-200 flex items-center justify-center mx-auto mb-3">
              <Server className="h-6 w-6 text-slate-600" />
            </div>
            <p className="text-slate-500 text-sm">No virtual machines found</p>
            {canWriteVm ? (
              <Link
                to="/vms/create"
                className="inline-flex items-center gap-1.5 mt-3 text-sm text-primary-400 hover:text-primary-300 transition-colors"
              >
                <Plus className="h-3.5 w-3.5" />
                Create your first VM
              </Link>
            ) : null}
          </div>
        ) : (
          <div className="divide-y divide-primary-700/10">
            {recentVms.map((vm, i) => (
              <Link
                key={vm.id}
                to={`/vms/${vm.id}`}
                className="flex items-center gap-3 px-4 py-2.5 table-row-hover group animate-fade-in"
                style={{ animationDelay: `${i * 30}ms` }}
              >
                <span className={`status-dot-${vm.status === 'running' ? 'running' : vm.status === 'failed' ? 'failed' : vm.status === 'starting' ? 'starting' : 'stopped'}`} />
                <span className="text-sm text-slate-200 font-medium group-hover:text-primary-400 transition-colors min-w-[140px]">
                  {vm.name}
                </span>
                <span className={`text-xs capitalize min-w-[70px] font-medium ${getStatusColor(vm.status)}`}>
                  {vm.status}
                </span>
                <span className="text-[10px] text-slate-600 font-mono px-1.5 py-0.5 rounded bg-surface-300/50">
                  {vm.namespace}
                </span>
                <span className="text-xs text-cpu font-mono ml-auto">
                  {vm.cpu} CPU
                </span>
                <span className="text-xs text-memory font-mono">
                  {vm.memory}
                </span>
                {vm.ip_address && (
                  <span className="text-xs text-network font-mono">
                    {vm.ip_address}
                  </span>
                )}
                <ArrowRight className="h-3 w-3 text-slate-600 opacity-0 group-hover:opacity-100 group-hover:translate-x-0.5 transition-all" />
              </Link>
            ))}
          </div>
        )}
      </div>

      {/* Capacity Forecast */}
      {capacity && (
        <div className="grid grid-cols-2 gap-4 mt-6">
          {capacity.cpu_exhaustion_days != null && (
            <div className={`bg-surface-100 rounded-lg border p-4 ${
              capacity.cpu_exhaustion_days < 7 ? 'border-danger/30' : capacity.cpu_exhaustion_days < 30 ? 'border-warning/30' : 'border-primary-700/20'
            }`}>
              <div className="text-xs text-slate-500 uppercase tracking-wider">CPU Capacity</div>
              <div className={`text-2xl font-bold mt-1 ${
                capacity.cpu_exhaustion_days < 7 ? 'text-danger' : capacity.cpu_exhaustion_days < 30 ? 'text-warning' : 'text-success'
              }`}>
                {capacity.cpu_exhaustion_days} days
              </div>
              <div className="text-xs text-slate-500 mt-1">until exhaustion at current rate</div>
            </div>
          )}
          {capacity.memory_exhaustion_days != null && (
            <div className={`bg-surface-100 rounded-lg border p-4 ${
              capacity.memory_exhaustion_days < 7 ? 'border-danger/30' : capacity.memory_exhaustion_days < 30 ? 'border-warning/30' : 'border-primary-700/20'
            }`}>
              <div className="text-xs text-slate-500 uppercase tracking-wider">Memory Capacity</div>
              <div className={`text-2xl font-bold mt-1 ${
                capacity.memory_exhaustion_days < 7 ? 'text-danger' : capacity.memory_exhaustion_days < 30 ? 'text-warning' : 'text-success'
              }`}>
                {capacity.memory_exhaustion_days} days
              </div>
              <div className="text-xs text-slate-500 mt-1">until exhaustion at current rate</div>
            </div>
          )}
        </div>
      )}

      {capacity && capacity.recommendations.length > 0 && (
        <div className="mt-4 bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-2">Capacity Recommendations</h3>
          <div className="space-y-1.5">
            {capacity.recommendations.map((rec, i) => (
              <div key={i} className="flex items-start gap-2 text-xs text-slate-400">
                <span className="text-primary-400">&bull;</span>
                {rec}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
