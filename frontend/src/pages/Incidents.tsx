// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import IncidentGraphView from "@/components/intelligence/IncidentGraphView";
import CopilotPanel from "@/components/intelligence/CopilotPanel";
import { Link } from "react-router-dom";
import {
  AlertTriangle,
  Server,
  HardDrive,
  Network,
  CheckCircle,
  RefreshCw,
} from "lucide-react";
import { getIncidents } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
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

function getSeverityBadge(severity: "normal" | "degraded" | "outage") {
  switch (severity) {
    case "normal":
      return (
        <span className="text-xs px-2.5 py-1 rounded-full bg-success/20 text-success font-medium uppercase">
          Normal
        </span>
      );
    case "degraded":
      return (
        <span className="text-xs px-2.5 py-1 rounded-full bg-warning/20 text-warning font-medium uppercase">
          Degraded
        </span>
      );
    case "outage":
      return (
        <span className="text-xs px-2.5 py-1 rounded-full bg-danger/20 text-danger font-medium uppercase">
          Outage
        </span>
      );
  }
}

function IncidentCard({ incident }: { incident: Incident }) {
  const [showGraph, setShowGraph] = useState(false);
  const [showCopilot, setShowCopilot] = useState(false);

  return (
    <div
      className={`bg-surface-100 rounded-lg border-l-4 p-4 ${
        incident.severity === "critical"
          ? "border-l-danger"
          : incident.severity === "warning"
            ? "border-l-warning"
            : "border-l-info"
      }`}
    >
      <div className="flex items-center gap-2 mb-2">
        {getIncidentIcon(incident.incident_type)}
        <span className="text-sm text-white font-medium">
          {incident.title}
        </span>
        <span
          className={`text-[10px] px-2 py-0.5 rounded-full uppercase font-medium ${getSeverityClasses(incident.severity)}`}
        >
          {incident.severity}
        </span>
      </div>
      <p className="text-xs text-slate-400 mb-3">{incident.description}</p>

      {/* Affected Resources */}
      <div className="flex gap-4 mb-3">
        {incident.affected_vms.length > 0 && (
          <div>
            <span className="text-[10px] text-slate-600 uppercase">VMs</span>
            <div className="flex flex-wrap gap-1 mt-1">
              {incident.affected_vms.map((vm) => (
                <Link
                  key={vm}
                  to={`/vms/${vm}`}
                  className="text-xs px-2 py-0.5 bg-surface-200 rounded text-slate-300 hover:text-primary-400"
                >
                  {vm}
                </Link>
              ))}
            </div>
          </div>
        )}
        {incident.affected_nodes.length > 0 && (
          <div>
            <span className="text-[10px] text-slate-600 uppercase">Nodes</span>
            <div className="flex flex-wrap gap-1 mt-1">
              {incident.affected_nodes.map((node) => (
                <span
                  key={node}
                  className="text-xs px-2 py-0.5 bg-surface-200 rounded text-slate-300"
                >
                  {node}
                </span>
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="flex gap-2 mb-3">
        <button
          type="button"
          onClick={() => setShowGraph(!showGraph)}
          className="text-xs px-2 py-1 rounded bg-surface-200 text-slate-300 hover:text-white"
        >
          {showGraph ? "Hide" : "Show"} correlation graph
        </button>
        <button
          type="button"
          onClick={() => setShowCopilot(!showCopilot)}
          className="text-xs px-2 py-1 rounded bg-primary-500/20 text-primary-300 hover:text-white"
        >
          {showCopilot ? "Hide" : "Ask"} Copilot
        </button>
      </div>
      {showGraph && (
        <div className="mb-3">
          <IncidentGraphView incidentId={incident.id} />
        </div>
      )}
      {showCopilot && (
        <div className="mb-3 border-t border-primary-700/20 pt-3">
          <CopilotPanel
            incidentId={incident.id}
            placeholder={`What caused: ${incident.title}?`}
          />
        </div>
      )}

      {/* Event timeline */}
      {incident.events.length > 0 && (
        <div className="border-t border-primary-700/20 pt-3 mt-3">
          <span className="text-[10px] text-slate-600 uppercase mb-2 block">
            Timeline
          </span>
          <div className="space-y-1.5">
            {incident.events.map((evt, i) => (
              <div key={i} className="flex items-start gap-2 text-xs">
                <span className="text-slate-600 font-mono whitespace-nowrap">
                  {new Date(evt.timestamp).toLocaleTimeString()}
                </span>
                <span className="text-slate-400">{evt.message}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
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

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  usePolling(fetchData, 15000);

  return (
    <div className="animate-fade-in">
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-2xl font-bold text-white flex items-center gap-2">
            Incidents
          </h2>
          <p className="text-sm text-slate-500 mt-0.5">
            Active incidents and system status
          </p>
        </div>
        <button
          onClick={fetchData}
          className="p-2 text-slate-400 hover:text-primary-400 hover:bg-surface-100 rounded-md transition-colors"
          aria-label="Refresh incidents"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && <ErrorAlert message={error} />}

      {/* Status Header */}
      {report && (
        <div className="glass-card rounded-lg p-4 mb-6 flex items-center justify-between">
          <div className="flex items-center gap-4">
            {getSeverityBadge(report.severity)}
            <div className="text-sm text-slate-400">
              <span className="text-white font-medium">
                {report.active_incidents.length}
              </span>{" "}
              active incident{report.active_incidents.length !== 1 ? "s" : ""}
              <span className="mx-2 text-slate-600">|</span>
              <span className="text-white font-medium">
                {report.affected_vm_count}
              </span>{" "}
              / {report.total_vm_count} VMs affected
            </div>
          </div>
          <span className="text-[10px] text-slate-600 font-mono">
            Checked {new Date(report.checked_at).toLocaleTimeString()}
          </span>
        </div>
      )}

      {/* Incidents List */}
      {loading && !report && (
        <div className="text-center py-12 text-slate-500 text-sm">
          Loading incidents...
        </div>
      )}

      {report && report.active_incidents.length === 0 && (
        <div className="glass-card rounded-lg p-12 text-center">
          <div className="w-16 h-16 rounded-2xl bg-success/10 flex items-center justify-center mx-auto mb-4">
            <CheckCircle className="h-8 w-8 text-success" />
          </div>
          <h3 className="text-lg font-semibold text-success mb-1">
            All Systems Operational
          </h3>
          <p className="text-sm text-slate-500">
            No active incidents detected. All VMs are healthy.
          </p>
        </div>
      )}

      {report && report.active_incidents.length > 0 && (
        <div className="space-y-4">
          {report.active_incidents.map((incident) => (
            <IncidentCard key={incident.id} incident={incident} />
          ))}
        </div>
      )}
    </div>
  );
}
