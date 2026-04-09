import { useState, useEffect, useCallback } from "react";
import {
  Network,
  Globe,
  AlertTriangle,
  Activity,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmNetworkDebug } from "@/services/api";
import type { NetworkDiagnostics } from "@/types";

interface NetworkDebugPanelProps {
  vmId: string;
}

function StatusBadge({ status }: { status: string }) {
  const lower = status.toLowerCase();
  let color = "text-slate-400 bg-slate-500/10";
  if (lower === "up") color = "text-success bg-success/10";
  else if (lower === "down") color = "text-danger bg-danger/10";
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded text-xs font-medium capitalize ${color}`}>
      {status}
    </span>
  );
}

export default function NetworkDebugPanel({ vmId }: NetworkDebugPanelProps) {
  const [data, setData] = useState<NetworkDiagnostics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchNetworkDebug = useCallback(async () => {
    try {
      setError(null);
      const result = await getVmNetworkDebug(vmId);
      setData(result);
    } catch {
      setError("Failed to load network diagnostics");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    getVmNetworkDebug(vmId)
      .then((result) => {
        if (!cancelled) setData(result);
      })
      .catch(() => {
        if (!cancelled) setError("Failed to load network diagnostics");
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmId, fetchNetworkDebug]);

  if (loading) return <LoadingSpinner message="Analyzing network..." />;
  if (error) return <ErrorAlert message={error} />;
  if (!data) return null;

  const severityBorder = (severity: string) => {
    const lower = severity.toLowerCase();
    if (lower === "critical") return "border-l-danger";
    if (lower === "warning") return "border-l-warning";
    return "border-l-info";
  };

  return (
    <div className="space-y-4 animate-fade-in">
      <div className="flex items-center gap-2 mb-2">
        <Network className="h-4 w-4 text-primary-400" />
        <h3 className="text-white font-medium text-sm">Network Diagnostics</h3>
      </div>

      {/* Interfaces Table */}
      {data.interfaces.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-primary-700/20">
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">Name</th>
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">Network</th>
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">Type</th>
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">IP</th>
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">MAC</th>
                  <th className="text-left text-xs text-slate-500 uppercase tracking-wider px-4 py-2">Status</th>
                </tr>
              </thead>
              <tbody>
                {data.interfaces.map((iface) => (
                  <tr key={iface.name} className="border-b border-primary-700/10 last:border-b-0">
                    <td className="px-4 py-2 text-white font-mono text-xs">{iface.name}</td>
                    <td className="px-4 py-2 text-slate-300 text-xs">{iface.network_name}</td>
                    <td className="px-4 py-2 text-slate-400 text-xs">{iface.network_type}</td>
                    <td className="px-4 py-2 text-primary-400 font-mono text-xs">{iface.ip_address || "\u2014"}</td>
                    <td className="px-4 py-2 text-slate-500 font-mono text-xs">{iface.mac_address || "\u2014"}</td>
                    <td className="px-4 py-2">
                      <StatusBadge status={iface.status} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* DNS Configuration */}
      {data.dns_status && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <Globe className="h-3.5 w-3.5 text-primary-400" />
            DNS Configuration
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div>
              <span className="text-[10px] text-slate-600">DNS Server</span>
              <div className="text-sm text-white font-mono">{data.dns_status.cluster_dns}</div>
            </div>
            <div>
              <span className="text-[10px] text-slate-600">Policy</span>
              <div className="text-sm text-slate-300">{data.dns_status.dns_policy}</div>
            </div>
            <div>
              <span className="text-[10px] text-slate-600">Search Domains</span>
              <div className="flex flex-wrap gap-1 mt-0.5">
                {data.dns_status.search_domains.map((domain) => (
                  <span
                    key={domain}
                    className="text-xs px-1.5 py-0.5 bg-surface-50 text-slate-400 rounded font-mono"
                  >
                    {domain}
                  </span>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Network Issues */}
      {data.issues.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <AlertTriangle className="h-3.5 w-3.5 text-warning" />
            Network Issues
          </h3>
          <div className="space-y-2">
            {data.issues.map((issue, i) => (
              <div
                key={i}
                className={`p-3 bg-surface-50 rounded border-l-4 ${severityBorder(issue.severity)}`}
              >
                <div className="flex items-center justify-between">
                  <span className="text-sm text-white font-medium">{issue.title}</span>
                  <span className={`text-[10px] uppercase font-medium ${
                    issue.severity.toLowerCase() === "critical"
                      ? "text-danger"
                      : issue.severity.toLowerCase() === "warning"
                        ? "text-warning"
                        : "text-info"
                  }`}>
                    {issue.severity}
                  </span>
                </div>
                <p className="text-xs text-slate-400 mt-1">{issue.description}</p>
                {issue.interface && (
                  <span className="text-[10px] text-slate-600 font-mono mt-1 inline-block">
                    Interface: {issue.interface}
                  </span>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Network Events */}
      {data.network_events.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <Activity className="h-3.5 w-3.5 text-primary-400" />
            Network Events
          </h3>
          <div className="relative ml-2">
            <div className="absolute left-1.5 top-2 bottom-2 border-l-2 border-primary-700/30" />
            <div className="space-y-3">
              {data.network_events.map((event, i) => {
                const isWarning = event.event_type?.toLowerCase() === "warning";
                const dotColor = isWarning ? "bg-warning" : "bg-success";
                return (
                  <div key={i} className="relative pl-6">
                    <div className={`absolute left-0 top-1.5 h-3 w-3 rounded-full border-2 border-surface-100 ${dotColor}`} />
                    <div>
                      <div className="flex items-center gap-2 flex-wrap">
                        {event.reason && (
                          <span className={`text-xs font-medium ${isWarning ? "text-warning" : "text-success"}`}>
                            {event.reason}
                          </span>
                        )}
                        {event.last_timestamp && (
                          <span className="text-[10px] text-slate-600">
                            {new Date(event.last_timestamp).toLocaleString()}
                          </span>
                        )}
                      </div>
                      {event.message && (
                        <p className="text-sm text-slate-400 mt-0.5">{event.message}</p>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Empty state */}
      {data.interfaces.length === 0 && data.issues.length === 0 && data.network_events.length === 0 && !data.dns_status && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-6 text-center">
          <Network className="h-8 w-8 text-slate-600 mx-auto mb-2" />
          <p className="text-slate-400 text-sm">No network diagnostic data available</p>
        </div>
      )}
    </div>
  );
}
