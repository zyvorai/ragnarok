// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useRef } from "react";
import { Link } from "react-router-dom";
import { AlertTriangle, AlertCircle, X } from "lucide-react";
import { getIncidents } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
import { useToastStore } from "@/stores/toast";
import type { IncidentReport } from "@/types";

export default function IncidentBanner() {
  const [report, setReport] = useState<IncidentReport | null>(null);
  const [dismissed, setDismissed] = useState(false);
  const addToast = useToastStore((s) => s.addToast);
  // Tracks the last (severity, count) signature we've already surfaced, so a
  // still-ongoing incident doesn't re-notify on every 30s poll — only genuine
  // transitions (new incident, escalation, more VMs affected) feed
  // NotificationBell's shared history/badge, the "one notification surface"
  // this banner and the bell both draw from.
  const lastSignature = useRef<string | null>(null);

  const fetchIncidents = useCallback(async () => {
    try {
      const data = await getIncidents();
      setReport(data);
      if (data.severity !== "normal") setDismissed(false);

      const signature =
        data.severity === "normal"
          ? null
          : `${data.severity}:${data.active_incidents.length}:${data.affected_vm_count}`;
      if (signature && signature !== lastSignature.current) {
        addToast(
          `${data.active_incidents.length} active incident${data.active_incidents.length > 1 ? "s" : ""} — ${data.affected_vm_count} VMs affected`,
          data.severity === "outage" ? "error" : "info",
        );
      }
      lastSignature.current = signature;
    } catch {
      /* ignore */
    }
  }, [addToast]);

  // usePolling already fetches immediately on mount -- no separate effect needed.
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
