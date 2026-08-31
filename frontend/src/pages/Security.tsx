// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback } from "react";
import {
  ShieldCheck,
  AlertTriangle,
  AlertCircle,
  Info,
  CheckCircle,
  ChevronDown,
  ChevronRight,
} from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { SkeletonPage } from "@/components/ui/Skeleton";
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

  // usePolling already fetches immediately on mount -- no separate effect needed.
  usePolling(fetchReport, 30000);

  const toggleVm = (vmKey: string) => {
    setExpandedVm((prev) => (prev === vmKey ? null : vmKey));
  };

  if (loading) {
    return (
      <EditorialPage>
        <SkeletonPage />
      </EditorialPage>
    );
  }

  return (
    <EditorialPage>
      <PageHeader
        title="Security & Compliance"
        subtitle="Cluster security posture, compliance findings, and VM hardening"
        icon={<ShieldCheck className="h-7 w-7" />}
        onRefresh={fetchReport}
        refreshing={loading}
      />

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      {report && (
        <>
          <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <StatTile
              label="Average score"
              value={Math.round(report.average_score)}
              hint="Fleet security score"
              icon={ShieldCheck}
              tone={
                report.average_score >= 80
                  ? "success"
                  : report.average_score >= 50
                    ? "warning"
                    : "danger"
              }
            />
            <StatTile label="Total VMs" value={report.total_vms} icon={ShieldCheck} />
            <StatTile
              label="Critical"
              value={report.critical_count}
              hint="Findings requiring action"
              icon={AlertCircle}
              tone={report.critical_count > 0 ? "danger" : "success"}
            />
            <StatTile
              label="Warnings"
              value={report.warning_count}
              hint="Non-critical findings"
              icon={AlertTriangle}
              tone={report.warning_count > 0 ? "warning" : "default"}
            />
          </div>

          <SectionCard
            title="VM security reports"
            description="Expand a VM to review findings and remediation guidance."
            icon={<ShieldCheck className="h-4 w-4" />}
          >
            {report.vm_reports.length === 0 ? (
              <div className="py-8 text-center text-[var(--ed-ink-secondary)]">No VM security data available</div>
            ) : (
              <div className="divide-y divide-primary-700/10 overflow-hidden rounded-xl border border-primary-700/20">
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
                        className="w-full px-4 py-3 flex items-center gap-4 table-row-hover transition-colors text-left"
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
                                <span className="table-header inline-block mt-1 px-1.5 py-0.5 rounded bg-slate-700/50">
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
          </SectionCard>
        </>
      )}
    </EditorialPage>
  );
}
