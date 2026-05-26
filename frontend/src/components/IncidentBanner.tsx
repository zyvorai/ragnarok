// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useEffect } from "react";
import { Link } from "react-router-dom";
import { AlertTriangle, AlertCircle, X } from "lucide-react";
import { getIncidents } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
import type { IncidentReport } from "@/types";

export default function IncidentBanner() {
  const [report, setReport] = useState<IncidentReport | null>(null);
  const [dismissed, setDismissed] = useState(false);

  const fetchIncidents = useCallback(async () => {
    try {
      const data = await getIncidents();
      setReport(data);
      if (data.severity !== "normal") setDismissed(false);
    } catch {
      /* ignore */
    }
  }, []);

  useEffect(() => {
    fetchIncidents();
  }, [fetchIncidents]);

  usePolling(fetchIncidents, 30000);

  if (!report || report.severity === "normal" || dismissed) return null;

  const isOutage = report.severity === "outage";

  return (
    <div
      className={`px-4 py-2 flex items-center justify-between ${
        isOutage
          ? "bg-danger/10 border-b border-danger/30"
          : "bg-warning/10 border-b border-warning/30"
      }`}
    >
      <div className="flex items-center gap-3">
        {isOutage ? (
          <AlertTriangle className="h-4 w-4 text-danger" />
        ) : (
          <AlertCircle className="h-4 w-4 text-warning" />
        )}
        <span
          className={`text-sm font-medium ${isOutage ? "text-danger" : "text-warning"}`}
        >
          {report.active_incidents.length} active incident
          {report.active_incidents.length > 1 ? "s" : ""} &mdash;{" "}
          {report.affected_vm_count} VMs affected
        </span>
        <Link
          to="/incidents"
          className="text-xs text-primary-400 hover:text-primary-300 underline"
        >
          View details
        </Link>
      </div>
      <button
        onClick={() => setDismissed(true)}
        className="text-slate-500 hover:text-slate-300"
        aria-label="Dismiss incident banner"
      >
        <X className="h-4 w-4" />
      </button>
    </div>
  );
}
