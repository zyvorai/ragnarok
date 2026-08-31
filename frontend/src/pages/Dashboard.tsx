// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useMemo } from "react";
import { Link } from "react-router-dom";
import {
  Server,
  Activity,
  ArrowRight,
  Zap,
} from "lucide-react";
import EditorialPage from "@/components/editorial/EditorialPage";
import EditorialHero from "@/components/editorial/EditorialHero";
import SectionBand from "@/components/editorial/SectionBand";
import FeatureSlab from "@/components/editorial/FeatureSlab";
import Workbench from "@/components/editorial/Workbench";
import LearnMoreLink from "@/components/editorial/LearnMoreLink";
import ProductSubnav from "@/components/editorial/ProductSubnav";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import EstimatedWarning from "@/components/ui/EstimatedWarning";
import ZyraProactiveCard from "@/components/zyra/ZyraProactiveCard";
import OnboardingBanner from "@/components/OnboardingBanner";
import PriorityPanel, { type PriorityItem } from "@/components/shell/PriorityPanel";
import { getClusterMetrics, getCapacityForecast, getIncidents } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import { usePolling } from "@/hooks/usePolling";
import { useVmStore } from "@/stores/vm";
import { useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";
import { getStatusColor } from "@/utils/vm";
import { TABLE_TH_CLASS } from "@/utils/formClasses";
import { computeHealthScore, computeHealthSummary, computePriorityItems } from "@/utils/dashboardHealth";
import type { ClusterMetrics, CapacityForecast, IncidentReport } from "@/types";

function ResourceRow({
  label,
  value,
  unit,
  percentage,
}: {
  label: string;
  value: string;
  unit?: string;
  percentage: number;
}) {
  const tone =
    percentage >= 90 ? "text-[var(--ed-danger)]" : percentage >= 70 ? "text-[var(--ed-warning)]" : "text-[var(--ed-ink)]";
  return (
    <div className="py-4 border-b border-[var(--ed-hairline)] last:border-0">
      <div className="flex items-baseline justify-between gap-3">
        <span className="text-sm text-[var(--ed-ink-secondary)]">{label}</span>
        <span className={`ed-stat-value !text-2xl ${tone}`}>
          {value}
          {unit ? <span className="text-sm font-normal text-[var(--ed-ink-tertiary)] ml-1">{unit}</span> : null}
        </span>
      </div>
      <div className="mt-2 h-1 w-full rounded-full bg-[var(--ed-hairline)] overflow-hidden">
        <div
          className="h-full rounded-full bg-[var(--ed-accent)] transition-all duration-700"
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
  const [, setError] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const addToast = useToastStore((s) => s.addToast);
  const { vms, fetchVms } = useVmStore();
  const recentVms = vms.slice(0, 8);

  const runningCount = vms.filter((v) => v.status === "running").length;
  const stoppedCount = vms.filter((v) => v.status === "stopped").length;
  const failedCount = vms.filter((v) => v.status === "failed").length;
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
      setError((prev) => {
        if (!prev) {
          addToast("Failed to load dashboard data — see Incidents for details", "error");
        }
        return "Failed to load dashboard data";
      });
    } else {
      setError(null);
    }
    setRefreshing(false);
  }, [fetchVms, addToast]);

  usePolling(loadDashboard, 15000);

  const healthScore = useMemo(
    () => computeHealthScore(failedCount, openIncidents, metrics, capacity),
    [failedCount, openIncidents, metrics, capacity],
  );

  const healthSummary = useMemo(
    () => computeHealthSummary(failedCount, openIncidents.length, runningCount),
    [failedCount, openIncidents.length, runningCount],
  );

  const priorityItems = useMemo(
    (): PriorityItem[] => computePriorityItems(vms, openIncidents, capacity),
    [vms, openIncidents, capacity],
  );

  const title = user?.username
    ? `Welcome back, ${user.username}.`
    : "Attested compute. One console.";

  return (
    <EditorialPage>
      <ProductSubnav
        brand="Ragnarok"
        links={[
          { label: "Overview", href: "#top" },
          { label: "Family", href: "#family" },
          { label: "Fleet", href: "#fleet" },
          { label: "Workbench", href: "#workbench" },
        ]}
        cta={canWriteVm ? { label: "Create VM", to: "/vms/create" } : { label: "Browse VMs", to: "/vms" }}
      />
      <EditorialHero
        brand="Ragnarok"
        title={title}
        lede={healthSummary}
        actions={[
          ...(canWriteVm
            ? [{ label: "Create VM", to: "/vms/create", variant: "primary" as const }]
            : []),
          { label: "Browse VMs", to: "/vms", variant: "learn" as const },
        ]}
      />

      <SectionBand
        id="family"
        title="Which path fits your workload?"
        lede="Three products in one console — pick the story that matches how you run."
        variant="muted"
      >
        <div className="ed-feature-grid">
          <FeatureSlab
            title="Confidential"
            description="SEV-SNP and TDX attestation with fleet-wide trust scoring."
            to="/confidential"
          />
          <FeatureSlab
            title="Ephemera"
            description="Disposable VMs for CI, sandboxes, and short-lived burst."
            to="/ephemera"
          />
          <FeatureSlab
            title="Intelligence"
            description="Explainable recommendations and Zyra-assisted operations."
            to="/intelligence"
          />
        </div>
      </SectionBand>

      <SectionBand title="Fleet at a glance" lede={`Health score ${healthScore}/100.`} align="left" id="fleet">
        <OnboardingBanner />
        <div className="mb-6">
          <ZyraProactiveCard
            insight={`Fleet health score ${healthScore}/100 — ${healthSummary}`}
            question={
              failedCount > 0
                ? "Which VMs are unhealthy and what should I do?"
                : openIncidents.length > 0
                  ? "Summarize open incidents and recommended actions"
                  : "Give me a fleet health summary"
            }
          />
        </div>
        {priorityItems.length > 0 && (
          <div className="mb-8">
            <PriorityPanel items={priorityItems} />
          </div>
        )}
        <div className="grid grid-cols-2 gap-8 lg:grid-cols-4 mb-10">
          <StatTile label="Total VMs" value={vms.length} hint="Across all namespaces" icon={Server} tone="info" />
          <StatTile
            label="Running"
            value={runningCount}
            hint={vms.length > 0 ? `${((runningCount / vms.length) * 100).toFixed(0)}% of fleet` : "No VMs yet"}
            icon={Activity}
            tone="success"
          />
          <StatTile label="Stopped" value={stoppedCount} icon={Server} />
          <StatTile label="Failed" value={failedCount} icon={Zap} tone={failedCount > 0 ? "danger" : "default"} />
        </div>
        {metrics?.is_estimated && <EstimatedWarning />}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-10 mb-10">
          <div>
            <h3 className="ed-section-title !text-xl mb-2">Cluster resources</h3>
            <ResourceRow
              label="CPU usage"
              value={metrics?.cpu_usage_percent?.toFixed(1) ?? "—"}
              unit="%"
              percentage={metrics?.cpu_usage_percent ?? 0}
            />
            <ResourceRow
              label="Memory usage"
              value={metrics?.memory_usage_percent?.toFixed(1) ?? "—"}
              unit="%"
              percentage={metrics?.memory_usage_percent ?? 0}
            />
            <ResourceRow
              label="CPU cores"
              value={metrics?.total_cpu_cores?.toString() ?? "—"}
              unit="cores"
              percentage={metrics?.cpu_usage_percent ?? 0}
            />
            <ResourceRow
              label="Total memory"
              value={metrics?.total_memory_gb?.toString() ?? "—"}
              unit="GB"
              percentage={metrics?.memory_usage_percent ?? 0}
            />
          </div>
          {capacity &&
            (capacity.cpu_exhaustion_days != null || capacity.memory_exhaustion_days != null) && (
              <div>
                <h3 className="ed-section-title !text-xl mb-2">Capacity forecast</h3>
                {capacity.cpu_exhaustion_days != null && (
                  <div className="py-4 border-b border-[var(--ed-hairline)]">
                    <p className="text-sm text-[var(--ed-ink-secondary)]">CPU capacity</p>
                    <p className="ed-stat-value !text-2xl mt-1">{capacity.cpu_exhaustion_days} days</p>
                  </div>
                )}
                {capacity.memory_exhaustion_days != null && (
                  <div className="py-4">
                    <p className="text-sm text-[var(--ed-ink-secondary)]">Memory capacity</p>
                    <p className="ed-stat-value !text-2xl mt-1">{capacity.memory_exhaustion_days} days</p>
                  </div>
                )}
              </div>
            )}
        </div>
      </SectionBand>

      <SectionBand
        id="workbench"
        title="Virtual machines"
        lede="Recently active VMs — open a row for details."
        align="left"
        variant="muted"
        actions={<LearnMoreLink to="/vms">View all</LearnMoreLink>}
      >
        <Workbench>
          {recentVms.length === 0 ? (
            <div className="py-12 text-center">
              <Server className="h-8 w-8 text-[var(--ed-ink-tertiary)] mx-auto mb-3" />
              <p className="text-[var(--ed-ink-secondary)] text-sm">No virtual machines found</p>
              {canWriteVm ? (
                <Link to="/vms/create" className="ed-learn-more mt-4 inline-flex">
                  Create your first VM
                </Link>
              ) : null}
            </div>
          ) : (
            <DataTableShell className="!border-0 !rounded-none">
              <table className="w-full">
                <thead>
                  <tr className="border-b border-[var(--ed-hairline)]">
                    <th scope="col" className={TABLE_TH_CLASS}>
                      Name
                    </th>
                    <th scope="col" className={TABLE_TH_CLASS}>
                      Status
                    </th>
                    <th scope="col" className={TABLE_TH_CLASS}>
                      Namespace
                    </th>
                    <th scope="col" className={TABLE_TH_CLASS}>
                      CPU
                    </th>
                    <th scope="col" className={TABLE_TH_CLASS}>
                      Memory
                    </th>
                    <th scope="col" className={TABLE_TH_CLASS}>
                      IP
                    </th>
                    <th scope="col" className={`${TABLE_TH_CLASS} w-8`}>
                      <span className="sr-only">Open</span>
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[var(--ed-hairline)]">
                  {recentVms.map((vm) => (
                    <tr key={vm.id} className="group hover:bg-[var(--ed-hairline)]/50">
                      <td className="px-6 py-3">
                        <Link
                          to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`}
                          className="flex items-center gap-2 text-sm font-medium text-[var(--ed-ink)] group-hover:text-[var(--ed-accent)]"
                        >
                          <span
                            className={`status-dot-${vm.status === "running" ? "running" : vm.status === "failed" ? "failed" : vm.status === "starting" ? "starting" : "stopped"}`}
                          />
                          {vm.name}
                        </Link>
                      </td>
                      <td className={`px-6 py-3 text-xs capitalize font-medium ${getStatusColor(vm.status)}`}>
                        {vm.status}
                      </td>
                      <td className="px-6 py-3 text-xs font-mono text-[var(--ed-ink-secondary)]">{vm.namespace}</td>
                      <td className="px-6 py-3 text-xs font-mono">{vm.cpu} CPU</td>
                      <td className="px-6 py-3 text-xs font-mono">{vm.memory}</td>
                      <td className="px-6 py-3 text-xs font-mono">{vm.ip_address || "—"}</td>
                      <td className="px-6 py-3">
                        <Link
                          to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`}
                          className="inline-flex text-[var(--ed-ink-tertiary)] hover:text-[var(--ed-accent)]"
                        >
                          <ArrowRight className="h-3 w-3 opacity-0 group-hover:opacity-100 transition-all" />
                        </Link>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </DataTableShell>
          )}
        </Workbench>
        {refreshing ? (
          <p className="mt-3 text-center text-xs text-[var(--ed-ink-tertiary)]">Refreshing…</p>
        ) : null}
      </SectionBand>
    </EditorialPage>
  );
}
