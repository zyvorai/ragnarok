// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback } from "react";
import IncidentGraphView from "@/components/intelligence/IncidentGraphView";
import ZyraProactiveCard from "@/components/zyra/ZyraProactiveCard";
import { useShellUi } from "@/contexts/ShellUiContext";
import { useZyraContext } from "@/contexts/ZyraContext";
import { Link } from "react-router-dom";
import {
  AlertTriangle,
  CheckCircle,
  Clock,
  HardDrive,
  Network,
  Server,
  ShieldAlert,
} from "lucide-react";
import { getIncidents } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import ErrorAlert from "@/components/ui/ErrorAlert";
import type { IncidentReport, Incident } from "@/types";

function getIncidentIcon(incidentType: string) {
  switch (incidentType) {
    case "node_failure":
      return <Server className="h-4 w-4 text-danger" />;
    case "storage_issue":
      return <HardDrive className="h-4 w-4 text-warning" />;
    case "network_issue":
      return <Network className="h-4 w-4 text-warning" />;
    case "mass_vm_failure":
      return <AlertTriangle className="h-4 w-4 text-danger" />;
    default:
      return <AlertTriangle className="h-4 w-4 text-warning" />;
  }
}

function getSeverityClasses(severity: string): string {
  switch (severity) {
    case "critical":
      return "bg-danger/20 text-danger";
    case "warning":
      return "bg-warning/20 text-warning";
    case "info":
      return "bg-info/20 text-info";
    default:
      return "bg-slate-500/20 text-slate-400";
  }
}

function severityTone(severity: "normal" | "degraded" | "outage"): "success" | "warning" | "danger" {
  switch (severity) {
    case "outage":
      return "danger";
    case "degraded":
      return "warning";
    default:
      return "success";
  }
}

function IncidentCard({ incident }: { incident: Incident }) {
  const [showGraph, setShowGraph] = useState(false);
  const { openZyra } = useShellUi();
  const { setPendingQuestion } = useZyraContext();

  return (
    <article
      className={`dash-card rounded-xl border-l-4 p-5 ${
        incident.severity === "critical"
          ? "border-l-danger"
          : incident.severity === "warning"
            ? "border-l-warning"
            : "border-l-info"
      }`}
    >
      <div className="mb-2 flex items-center gap-2">
        {getIncidentIcon(incident.incident_type)}
        <span className="text-sm font-medium text-white">{incident.title}</span>
        <span
          className={`rounded-full px-2 py-0.5 text-[10px] font-semibold uppercase ${getSeverityClasses(incident.severity)}`}
        >
          {incident.severity}
        </span>
      </div>
      <p className="mb-4 text-sm text-slate-400">{incident.description}</p>

      <div className="mb-4 flex flex-wrap gap-4">
        {incident.affected_vms.length > 0 && (
          <div>
            <span className="text-[10px] uppercase tracking-wide text-slate-600">VMs</span>
            <div className="mt-1 flex flex-wrap gap-1">
              {incident.affected_vms.map((vm) => (
                <Link
                  key={vm}
                  to={`/vms/${vm}`}
                  className="context-chip hover:text-primary-400 no-underline"
                >
                  {vm}
                </Link>
              ))}
            </div>
          </div>
        )}
        {incident.affected_nodes.length > 0 && (
          <div>
            <span className="text-[10px] uppercase tracking-wide text-slate-600">Nodes</span>
            <div className="mt-1 flex flex-wrap gap-1">
              {incident.affected_nodes.map((node) => (
                <span
                  key={node}
                  className="context-chip"
                >
                  {node}
                </span>
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="mb-3 flex gap-2">
        <button
          type="button"
          onClick={() => setShowGraph(!showGraph)}
          className="tab-chip text-xs"
        >
          {showGraph ? "Hide" : "Show"} correlation graph
        </button>
        <button
          type="button"
          onClick={() => {
            setPendingQuestion(`What caused: ${incident.title}?`);
            openZyra();
          }}
          className="rounded-lg bg-primary-500/20 px-3 py-1.5 text-xs text-primary-300 hover:text-white"
        >
          Ask Zyra
        </button>
      </div>

      <ZyraProactiveCard
        insight={`${incident.severity} incident: ${incident.title}`}
        question={`What caused: ${incident.title}?`}
      />

      {showGraph && (
        <div className="mb-3">
          <IncidentGraphView incidentId={incident.id} />
        </div>
      )}

      {incident.events.length > 0 && (
        <div className="mt-4 border-t border-primary-700/20 pt-3">
          <span className="mb-2 block text-[10px] uppercase tracking-wide text-slate-600">
            Timeline
          </span>
          <div className="space-y-2">
            {incident.events.map((evt, i) => (
              <div key={i} className="flex items-start gap-3 text-xs">
                <span className="whitespace-nowrap font-mono text-slate-600">
                  {new Date(evt.timestamp).toLocaleTimeString()}
                </span>
                <span className="text-slate-400">{evt.message}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </article>
  );
}

export default function Incidents() {
  const [report, setReport] = useState<IncidentReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const fetchData = useCallback(async () => {
    try {
      const data = await getIncidents();
      setReport(data);
      setError(null);
    } catch {
      setError("Failed to load incident data");
    } finally {
      setLoading(false);
    }
  }, []);

  // usePolling already fetches immediately on mount -- no separate effect needed.
  usePolling(fetchData, 15000);

  const activeCount = report?.active_incidents.length ?? 0;
  const affectedPct =
    report && report.total_vm_count > 0
      ? Math.round((report.affected_vm_count / report.total_vm_count) * 100)
      : 0;

  return (
    <EditorialPage>
      <PageHeader
        title="Incidents"
        subtitle="Active incidents and system status"
        icon={<AlertTriangle className="h-7 w-7" />}
        onRefresh={fetchData}
        refreshing={loading}
      />

      {error && <ErrorAlert message={error} />}

      {report && (
        <>
          <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <StatTile
              label="System status"
              value={report.severity.toUpperCase()}
              hint={
                report.severity === "normal"
                  ? "All systems operational"
                  : "Attention required"
              }
              icon={ShieldAlert}
              tone={severityTone(report.severity)}
            />
            <StatTile
              label="Active incidents"
              value={activeCount}
              hint={activeCount === 1 ? "1 open incident" : `${activeCount} open incidents`}
              icon={AlertTriangle}
              tone={activeCount > 0 ? "danger" : "success"}
            />
            <StatTile
              label="VMs affected"
              value={`${report.affected_vm_count} / ${report.total_vm_count}`}
              hint={report.total_vm_count > 0 ? `${affectedPct}% of fleet` : "No VMs"}
              icon={Server}
              tone={report.affected_vm_count > 0 ? "warning" : "default"}
            />
            <StatTile
              label="Last checked"
              value={new Date(report.checked_at).toLocaleTimeString([], {
                hour: "2-digit",
                minute: "2-digit",
              })}
              hint={new Date(report.checked_at).toLocaleDateString()}
              icon={Clock}
              tone="default"
            />
          </div>

          <SectionCard
            title="Fleet health summary"
            description="Live incident scan across VMs and cluster resources."
            icon={<ShieldAlert className="h-4 w-4" />}
            badge={
              <span
                className={`rounded-full px-2.5 py-0.5 text-[10px] font-semibold uppercase ${
                  report.severity === "normal"
                    ? "bg-success/20 text-success"
                    : report.severity === "degraded"
                      ? "bg-warning/20 text-warning"
                      : "bg-danger/20 text-danger"
                }`}
              >
                {report.severity}
              </span>
            }
          >
            <div className="flex flex-wrap items-center justify-between gap-3 text-sm text-slate-400">
              <p>
                <span className="font-semibold text-white">{activeCount}</span> active incident
                {activeCount !== 1 ? "s" : ""}
                <span className="mx-2 text-slate-600">·</span>
                <span className="font-semibold text-white">{report.affected_vm_count}</span> of{" "}
                <span className="font-semibold text-white">{report.total_vm_count}</span> VMs
                affected
              </p>
              <span className="font-mono text-xs text-slate-500">
                Checked {new Date(report.checked_at).toLocaleString()}
              </span>
            </div>
          </SectionCard>
        </>
      )}

      {loading && !report && (
        <SectionCard title="Loading incidents" icon={<Clock className="h-4 w-4" />}>
          <p className="text-sm text-[var(--ed-ink-secondary)]">Scanning cluster for active incidents…</p>
        </SectionCard>
      )}

      {report && activeCount === 0 && (
        <SectionCard
          title="All systems operational"
          description="No active incidents detected. All VMs are healthy."
          icon={<CheckCircle className="h-4 w-4 text-success" />}
        >
          <div className="flex flex-col items-center py-8 text-center">
            <div className="mb-4 flex h-16 w-16 items-center justify-center rounded-2xl bg-success/10">
              <CheckCircle className="h-8 w-8 text-success" />
            </div>
            <p className="text-sm text-[var(--ed-ink-secondary)]">
              Incident polling runs every 15 seconds. You will be notified when something changes.
            </p>
          </div>
        </SectionCard>
      )}

      {report && activeCount > 0 && (
        <SectionCard
          title="Active incidents"
          description={`${activeCount} incident${activeCount !== 1 ? "s" : ""} require attention.`}
          icon={<AlertTriangle className="h-4 w-4 text-danger" />}
        >
          <div className="space-y-4">
            {report.active_incidents.map((incident) => (
              <IncidentCard key={incident.id} incident={incident} />
            ))}
          </div>
        </SectionCard>
      )}
    </EditorialPage>
  );
}
