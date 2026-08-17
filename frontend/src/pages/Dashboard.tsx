// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback, useMemo } from "react";
import { Link } from "react-router-dom";
import {
  Server,
  Activity,
  ArrowRight,
  Cpu,
  MemoryStick,
  Zap,
  HardDrive,
  Plus,
} from "lucide-react";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import PanelCard from "@/components/ui/PanelCard";
import EstimatedWarning from "@/components/ui/EstimatedWarning";
import ZeusProactiveCard from "@/components/zeus/ZeusProactiveCard";
import OnboardingBanner from "@/components/OnboardingBanner";
import DashboardHero from "@/components/shell/DashboardHero";
import PriorityPanel, { type PriorityItem } from "@/components/shell/PriorityPanel";
import { getClusterMetrics, getCapacityForecast, getIncidents } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import { useVmStore } from "@/stores/vm";
import { useAuthStore } from "@/stores/auth";
import { getStatusColor } from "@/utils/vm";
import { TABLE_TH_CLASS } from "@/utils/formClasses";
import type { ClusterMetrics, CapacityForecast, IncidentReport } from "@/types";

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
    <div className="dash-card rounded-lg p-4 transition-all hover:scale-[1.01]">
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
      <div className="w-full h-2 shell-canvas rounded-full overflow-hidden">
        <div
          className={`h-full rounded-full transition-all duration-700 ease-out ${gaugeClass}`}
          style={{ width: `${Math.min(percentage, 100)}%` }}
        />
      </div>
    </div>
  );
}

export default function Dashboard() {
  const { canWriteVm } = usePermissions();
  const user = useAuthStore((s) => s.user);
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const [capacity, setCapacity] = useState<CapacityForecast | null>(null);
  const [incidents, setIncidents] = useState<IncidentReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const { vms, fetchVms } = useVmStore();
  const recentVms = vms.slice(0, 8);

  const runningCount = vms.filter(v => v.status === "running").length;
  const stoppedCount = vms.filter(v => v.status === "stopped").length;
  const failedCount = vms.filter(v => v.status === "failed").length;
  const openIncidents = useMemo(
    () => incidents?.active_incidents ?? [],
    [incidents?.active_incidents],
  );

  const loadDashboard = useCallback(async () => {
    setRefreshing(true);
    const [clusterMetrics, vmResult, capacityResult, incidentsResult] = await Promise.allSettled([
      getClusterMetrics(),
      fetchVms(),
      getCapacityForecast(),
      getIncidents(),
    ]);
    if (clusterMetrics.status === "fulfilled") {
      setMetrics(clusterMetrics.value);
    }
    if (capacityResult.status === "fulfilled") {
      setCapacity(capacityResult.value);
    }
    if (incidentsResult.status === "fulfilled") {
      setIncidents(incidentsResult.value);
    }
    if (clusterMetrics.status === "rejected" && vmResult.status === "rejected") {
      setError("Failed to load dashboard data");
    } else {
      setError(null);
    }
    setRefreshing(false);
  }, [fetchVms]);

  useEffect(() => {
    loadDashboard();
  }, [loadDashboard]);

  const pollStatus = usePolling(loadDashboard, 15000);

  const healthScore = useMemo(() => {
    let score = 100;
    score -= failedCount * 12;
    score -= openIncidents.filter((i) => i.severity === "critical").length * 15;
    score -= openIncidents.filter((i) => i.severity === "warning").length * 5;
    if ((metrics?.cpu_usage_percent ?? 0) > 90) score -= 10;
    if ((metrics?.memory_usage_percent ?? 0) > 90) score -= 10;
    if (capacity?.cpu_exhaustion_days != null && capacity.cpu_exhaustion_days < 7) score -= 8;
    if (capacity?.memory_exhaustion_days != null && capacity.memory_exhaustion_days < 7) score -= 8;
    return Math.max(0, Math.min(100, score));
  }, [failedCount, openIncidents, metrics, capacity]);

  const healthSummary = useMemo(() => {
    const parts: string[] = [];
    if (failedCount > 0) parts.push(`${failedCount} failed VM${failedCount === 1 ? "" : "s"}`);
    if (openIncidents.length > 0) {
      parts.push(`${openIncidents.length} open incident${openIncidents.length === 1 ? "" : "s"}`);
    }
    if (runningCount > 0) parts.push(`${runningCount} running`);
    if (parts.length === 0) return "Fleet is healthy — no urgent issues detected.";
    return parts.join(" · ");
  }, [failedCount, openIncidents.length, runningCount]);

  const priorityItems = useMemo((): PriorityItem[] => {
    const items: PriorityItem[] = [];
    vms
      .filter((v) => v.status === "failed")
      .slice(0, 3)
      .forEach((v) => {
        items.push({
          id: `vm-failed-${v.id}`,
          title: `Failed VM: ${v.name}`,
          detail: `${v.namespace} — investigate and restart or recreate`,
          state: "hot",
          href: `/vms/${encodeURIComponent(v.namespace)}/${encodeURIComponent(v.id)}`,
          icon: "vm",
        });
      });
    openIncidents.slice(0, 3).forEach((inc) => {
      items.push({
        id: `inc-${inc.id}`,
        title: inc.title,
        detail: `${inc.severity} · ${inc.incident_type.replace(/_/g, " ")}`,
        state: inc.severity === "critical" ? "hot" : "warn",
        href: "/incidents",
        icon: "incident",
      });
    });
    if (capacity?.cpu_exhaustion_days != null && capacity.cpu_exhaustion_days < 14) {
      items.push({
        id: "cap-cpu",
        title: "CPU capacity runway low",
        detail: `${capacity.cpu_exhaustion_days} days until exhaustion at current rate`,
        state: capacity.cpu_exhaustion_days < 7 ? "hot" : "warn",
        href: "/metrics",
        icon: "capacity",
      });
    }
    if (capacity?.memory_exhaustion_days != null && capacity.memory_exhaustion_days < 14) {
      items.push({
        id: "cap-mem",
        title: "Memory capacity runway low",
        detail: `${capacity.memory_exhaustion_days} days until exhaustion at current rate`,
        state: capacity.memory_exhaustion_days < 7 ? "hot" : "warn",
        href: "/metrics",
        icon: "capacity",
      });
    }
    return items.slice(0, 5);
  }, [vms, openIncidents, capacity]);

  return (
    <div className="animate-fade-in space-y-6">
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
        <div className="lg:col-span-2">
          <DashboardHero
            username={user?.username}
            healthSummary={healthSummary}
            healthScore={healthScore}
            onRefresh={loadDashboard}
            refreshing={refreshing}
            canWriteVm={canWriteVm}
            lastUpdatedAt={pollStatus.lastUpdatedAt}
            pollError={pollStatus.error}
          />
        </div>
        <PriorityPanel items={priorityItems} />
      </div>

      <ZeusProactiveCard
        insight={`Fleet health score ${healthScore}/100 — ${healthSummary}`}
        question={
          failedCount > 0
            ? "Which VMs are unhealthy and what should I do?"
            : openIncidents.length > 0
              ? "Summarize open incidents and recommended actions"
              : "Give me a fleet health summary"
        }
      />

      <OnboardingBanner />

      {error && <ErrorAlert message={error} />}
      {metrics?.is_estimated && <EstimatedWarning />}

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Total VMs"
          value={vms.length}
          hint="Across all namespaces"
          icon={Server}
          tone="info"
        />
        <StatTile
          label="Running"
          value={runningCount}
          hint={vms.length > 0 ? `${((runningCount / vms.length) * 100).toFixed(0)}% of fleet` : "No VMs yet"}
          icon={Activity}
          tone="success"
        />
        <StatTile
          label="Stopped"
          value={stoppedCount}
          icon={Server}
        />
        <StatTile
          label="Failed"
          value={failedCount}
          icon={Zap}
          tone={failedCount > 0 ? "danger" : "default"}
        />
      </div>

      <SectionCard
        title="Cluster resources"
        description="Live CPU and memory utilization across the fleet."
        icon={<Cpu className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-4">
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
      </SectionCard>

      <SectionCard
        title="Virtual machines"
        description="Recently active VMs — open a row for details."
        icon={<Server className="h-4 w-4" />}
        actions={
          <Link
            to="/vms"
            className="flex items-center gap-1 text-xs text-slate-500 hover:text-primary-400 transition-colors group"
          >
            View all <ArrowRight className="h-3 w-3 group-hover:translate-x-0.5 transition-transform" />
          </Link>
        }
      >
        {recentVms.length === 0 ? (
          <div className="py-8 text-center">
            <div className="dash-card mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl">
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
          <DataTableShell>
            <table className="w-full">
              <thead>
                <tr className="border-b border-slate-700/50">
                  <th scope="col" className={TABLE_TH_CLASS}>Name</th>
                  <th scope="col" className={TABLE_TH_CLASS}>Status</th>
                  <th scope="col" className={TABLE_TH_CLASS}>Namespace</th>
                  <th scope="col" className={TABLE_TH_CLASS}>CPU</th>
                  <th scope="col" className={TABLE_TH_CLASS}>Memory</th>
                  <th scope="col" className={TABLE_TH_CLASS}>IP</th>
                  <th scope="col" className={`${TABLE_TH_CLASS} w-8`}><span className="sr-only">Open</span></th>
                </tr>
              </thead>
              <tbody className="divide-y divide-primary-700/20">
                {recentVms.map((vm, i) => (
                  <tr
                    key={vm.id}
                    className="table-row-hover group animate-fade-in"
                    style={{ animationDelay: `${i * 30}ms` }}
                  >
                    <td className="px-6 py-3">
                      <Link
                        to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`}
                        className="flex items-center gap-2 text-sm text-slate-200 font-medium group-hover:text-primary-400 transition-colors"
                      >
                        <span className={`status-dot-${vm.status === 'running' ? 'running' : vm.status === 'failed' ? 'failed' : vm.status === 'starting' ? 'starting' : 'stopped'}`} />
                        {vm.name}
                      </Link>
                    </td>
                    <td className={`px-6 py-3 text-xs capitalize font-medium ${getStatusColor(vm.status)}`}>
                      {vm.status}
                    </td>
                    <td className="px-6 py-3">
                      <span className="text-[10px] text-slate-600 font-mono px-1.5 py-0.5 rounded shell-canvas/50">
                        {vm.namespace}
                      </span>
                    </td>
                    <td className="px-6 py-3 text-xs text-cpu font-mono">{vm.cpu} CPU</td>
                    <td className="px-6 py-3 text-xs text-memory font-mono">{vm.memory}</td>
                    <td className="px-6 py-3 text-xs text-network font-mono">
                      {vm.ip_address || "—"}
                    </td>
                    <td className="px-6 py-3">
                      <Link to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`} className="inline-flex text-slate-600 hover:text-primary-400">
                        <ArrowRight className="h-3 w-3 opacity-0 group-hover:opacity-100 group-hover:translate-x-0.5 transition-all" />
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </DataTableShell>
        )}
      </SectionCard>

      {capacity && (capacity.cpu_exhaustion_days != null || capacity.memory_exhaustion_days != null) && (
        <SectionCard
          title="Capacity forecast"
          description="Projected time until resource exhaustion at current growth rate."
          icon={<HardDrive className="h-4 w-4" />}
        >
          <div className="grid grid-cols-2 gap-4">
            {capacity.cpu_exhaustion_days != null && (
              <PanelCard className={`${
                capacity.cpu_exhaustion_days < 7 ? 'border-danger/30' : capacity.cpu_exhaustion_days < 30 ? 'border-warning/30' : 'border-primary-700/20'
              }`}>
                <div className="text-xs text-slate-500 uppercase tracking-wider">CPU Capacity</div>
                <div className={`text-2xl font-bold mt-1 ${
                  capacity.cpu_exhaustion_days < 7 ? 'text-danger' : capacity.cpu_exhaustion_days < 30 ? 'text-warning' : 'text-success'
                }`}>
                  {capacity.cpu_exhaustion_days} days
                </div>
                <div className="text-xs text-slate-500 mt-1">until exhaustion at current rate</div>
              </PanelCard>
            )}
            {capacity.memory_exhaustion_days != null && (
              <PanelCard className={`${
                capacity.memory_exhaustion_days < 7 ? 'border-danger/30' : capacity.memory_exhaustion_days < 30 ? 'border-warning/30' : 'border-primary-700/20'
              }`}>
                <div className="text-xs text-slate-500 uppercase tracking-wider">Memory Capacity</div>
                <div className={`text-2xl font-bold mt-1 ${
                  capacity.memory_exhaustion_days < 7 ? 'text-danger' : capacity.memory_exhaustion_days < 30 ? 'text-warning' : 'text-success'
                }`}>
                  {capacity.memory_exhaustion_days} days
                </div>
                <div className="text-xs text-slate-500 mt-1">until exhaustion at current rate</div>
              </PanelCard>
            )}
          </div>

          {capacity.recommendations.length > 0 && (
            <div className="mt-4">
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
        </SectionCard>
      )}
    </div>
  );
}
