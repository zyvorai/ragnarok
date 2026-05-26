// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import {
  ShieldCheck,
  AlertTriangle,
  AlertCircle,
  Info,
  CheckCircle,
  ChevronDown,
  ChevronRight,
  RefreshCw,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import SecurityBadge from "@/components/vm/SecurityBadge";
import { getClusterSecurity } from "@/services/api";
import type { ClusterSecurityReport, SecurityFinding } from "@/types";

function getSeverityIcon(severity: SecurityFinding["severity"]) {
  switch (severity) {
    case "critical":
      return <AlertCircle className="h-4 w-4 text-danger shrink-0 mt-0.5" />;
    case "warning":
      return <AlertTriangle className="h-4 w-4 text-warning shrink-0 mt-0.5" />;
    case "info":
      return <Info className="h-4 w-4 text-info shrink-0 mt-0.5" />;
    case "pass":
      return <CheckCircle className="h-4 w-4 text-success shrink-0 mt-0.5" />;
  }
}

function getSeverityBorder(severity: SecurityFinding["severity"]) {
  switch (severity) {
    case "critical":
      return "border-l-danger bg-danger/5";
    case "warning":
      return "border-l-warning bg-warning/5";
    case "info":
      return "border-l-info bg-info/5";
    case "pass":
      return "border-l-success bg-success/5";
  }
}

export default function Security() {
  const [report, setReport] = useState<ClusterSecurityReport | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [expandedVm, setExpandedVm] = useState<string | null>(null);

  const fetchReport = useCallback(async () => {
    try {
      setError(null);
      const data = await getClusterSecurity();
      setReport(data);
    } catch {
      setError("Failed to load security report");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchReport();
  }, [fetchReport]);

  usePolling(fetchReport, 30000);

  const toggleVm = (vmKey: string) => {
    setExpandedVm((prev) => (prev === vmKey ? null : vmKey));
  };

  if (loading) {
    return <LoadingSpinner message="Loading security report..." />;
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <div className="flex items-center gap-3">
          <ShieldCheck className="h-8 w-8 text-primary-400" />
          <h2 className="text-3xl font-bold text-white">Security &amp; Compliance</h2>
        </div>
        <button
          onClick={fetchReport}
          className="px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 transition-colors"
          aria-label="Refresh security report"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      {report && (
        <div className="space-y-6">
          {/* Stats cards */}
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <div className="text-xs text-slate-500 uppercase tracking-wider">
                Average Score
              </div>
              <div
                className={`text-3xl font-bold mt-1 ${
                  report.average_score >= 80
                    ? "text-success"
                    : report.average_score >= 50
                      ? "text-warning"
                      : "text-danger"
                }`}
              >
                {Math.round(report.average_score)}
              </div>
            </div>
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <div className="text-xs text-slate-500 uppercase tracking-wider">Total VMs</div>
              <div className="text-3xl font-bold mt-1 text-white">{report.total_vms}</div>
            </div>
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <div className="text-xs text-slate-500 uppercase tracking-wider">
                Critical Findings
              </div>
              <div className="text-3xl font-bold mt-1 text-danger">{report.critical_count}</div>
            </div>
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <div className="text-xs text-slate-500 uppercase tracking-wider">Warnings</div>
              <div className="text-3xl font-bold mt-1 text-warning">{report.warning_count}</div>
            </div>
          </div>

          {/* VM security table */}
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden">
            <div className="px-4 py-3 border-b border-primary-700/20">
              <h3 className="text-lg font-semibold text-white">VM Security Reports</h3>
            </div>

            {report.vm_reports.length === 0 ? (
              <div className="p-8 text-center text-slate-500">No VM security data available</div>
            ) : (
              <div className="divide-y divide-primary-700/10">
                {report.vm_reports.map((vmReport) => {
                  const vmKey = `${vmReport.namespace}/${vmReport.vm_name}`;
                  const isExpanded = expandedVm === vmKey;
                  const criticalCount = vmReport.findings.filter(
                    (f) => f.severity === "critical",
                  ).length;
                  const warningCount = vmReport.findings.filter(
                    (f) => f.severity === "warning",
                  ).length;
                  const infoCount = vmReport.findings.filter(
                    (f) => f.severity === "info",
                  ).length;
                  const passCount = vmReport.findings.filter(
                    (f) => f.severity === "pass",
                  ).length;

                  return (
                    <div key={vmKey}>
                      <button
                        onClick={() => toggleVm(vmKey)}
                        className="w-full px-4 py-3 flex items-center gap-4 hover:bg-surface-200/50 transition-colors text-left"
                      >
                        {isExpanded ? (
                          <ChevronDown className="h-4 w-4 text-slate-400 shrink-0" />
                        ) : (
                          <ChevronRight className="h-4 w-4 text-slate-400 shrink-0" />
                        )}
                        <div className="flex-1 min-w-0">
                          <span className="text-sm text-white font-medium">
                            {vmReport.vm_name}
                          </span>
                          <span className="text-xs text-slate-500 ml-2">
                            {vmReport.namespace}
                          </span>
                        </div>
                        <SecurityBadge score={vmReport.overall_score} />
                        <div className="flex items-center gap-3 text-xs">
                          {criticalCount > 0 && (
                            <span className="text-danger">{criticalCount} critical</span>
                          )}
                          {warningCount > 0 && (
                            <span className="text-warning">{warningCount} warning</span>
                          )}
                          {infoCount > 0 && (
                            <span className="text-info">{infoCount} info</span>
                          )}
                          {passCount > 0 && (
                            <span className="text-success">{passCount} pass</span>
                          )}
                        </div>
                      </button>

                      {isExpanded && vmReport.findings.length > 0 && (
                        <div className="px-4 pb-4 space-y-2 ml-8">
                          {vmReport.findings.map((finding) => (
                            <div
                              key={`${finding.category}-${finding.title}`}
                              className={`flex items-start gap-3 p-3 rounded border-l-2 ${getSeverityBorder(finding.severity)}`}
                            >
                              {getSeverityIcon(finding.severity)}
                              <div className="flex-1 min-w-0">
                                <div className="text-sm text-white font-medium">
                                  {finding.title}
                                </div>
                                <div className="text-xs text-slate-400 mt-0.5">
                                  {finding.description}
                                </div>
                                {finding.remediation && (
                                  <div className="text-xs text-primary-400 mt-1">
                                    {finding.remediation}
                                  </div>
                                )}
                                <span className="inline-block text-[10px] text-slate-500 mt-1 px-1.5 py-0.5 rounded bg-surface-200/50 uppercase tracking-wider">
                                  {finding.category}
                                </span>
                              </div>
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
