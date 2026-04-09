import { useState, useEffect, useCallback } from "react";
import {
  Monitor,
  HardDrive,
  Users,
  Wifi,
  AlertCircle,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmGuestInfo } from "@/services/api";
import { formatBytes } from "@/utils/format";
import type { GuestInfo } from "@/types";

interface GuestInfoPanelProps {
  vmId: string;
}

export default function GuestInfoPanel({ vmId }: GuestInfoPanelProps) {
  const [info, setInfo] = useState<GuestInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchGuestInfo = useCallback(async () => {
    try {
      setError(null);
      const data = await getVmGuestInfo(vmId);
      setInfo(data);
    } catch {
      setError("Failed to load guest agent information");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    getVmGuestInfo(vmId)
      .then((data) => {
        if (!cancelled) setInfo(data);
      })
      .catch(() => {
        if (!cancelled) setError("Failed to load guest agent information");
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmId, fetchGuestInfo]);

  if (loading) return <LoadingSpinner message="Loading guest agent data..." />;
  if (error) return <ErrorAlert message={error} />;
  if (!info) return null;

  // Agent not connected
  if (!info.agent_connected) {
    return (
      <div className="bg-surface-100 rounded-lg border border-danger/30 p-4">
        <div className="flex items-center gap-3">
          <AlertCircle className="h-5 w-5 text-danger shrink-0" />
          <div>
            <h3 className="text-white font-medium text-sm">Guest Agent Not Connected</h3>
            <p className="text-slate-400 text-xs mt-1">
              Install QEMU Guest Agent for VM insights
            </p>
          </div>
          <span className="ml-auto inline-flex items-center px-2 py-0.5 rounded-full text-xs bg-danger/10 text-danger">
            Disconnected
          </span>
        </div>
      </div>
    );
  }

  return (
    <div className="space-y-4 animate-fade-in">
      {/* Agent Status */}
      <div className="flex items-center gap-2 mb-2">
        <Monitor className="h-4 w-4 text-primary-400" />
        <h3 className="text-white font-medium text-sm">Guest Agent Insights</h3>
        <span className="inline-flex items-center px-2 py-0.5 rounded-full text-[10px] bg-success/10 text-success">
          Connected
        </span>
      </div>

      {/* OS Information */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
        <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3">Guest OS</h3>
        <div className="grid grid-cols-2 gap-3">
          <div>
            <span className="text-[10px] text-slate-600">Hostname</span>
            <div className="text-sm text-white font-medium">{info.hostname || "\u2014"}</div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">OS</span>
            <div className="text-sm text-white">{info.os_name} {info.os_version}</div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">Kernel</span>
            <div className="text-sm text-slate-300 font-mono">{info.kernel_version || "\u2014"}</div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">Timezone</span>
            <div className="text-sm text-slate-300">{info.timezone || "\u2014"}</div>
          </div>
        </div>
      </div>

      {/* Filesystems */}
      {info.filesystems.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <HardDrive className="h-3.5 w-3.5 text-primary-400" />
            Filesystems
          </h3>
          <div className="space-y-3">
            {info.filesystems.map((fs) => (
              <div key={`${fs.mount_point}-${fs.name}`}>
                <div className="flex items-center justify-between">
                  <div>
                    <span className="text-sm text-white">{fs.mount_point}</span>
                    <span className="text-xs text-slate-500 ml-2">{fs.fs_type}</span>
                  </div>
                  <span className="text-xs text-slate-400 font-mono">
                    {formatBytes(fs.used_bytes)} / {formatBytes(fs.total_bytes)}
                  </span>
                </div>
                <div className="h-1.5 bg-surface-200 rounded-full mt-1">
                  <div
                    className={`h-full rounded-full ${
                      fs.usage_percent > 90
                        ? "bg-danger"
                        : fs.usage_percent > 70
                          ? "bg-warning"
                          : "bg-success"
                    }`}
                    style={{ width: `${Math.min(fs.usage_percent, 100)}%` }}
                  />
                </div>
                <div className="text-[10px] text-slate-600 mt-0.5 text-right">
                  {fs.usage_percent.toFixed(1)}% used
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Logged-in Users */}
      {info.users.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <Users className="h-3.5 w-3.5 text-primary-400" />
            Logged-in Users
          </h3>
          <div className="space-y-2">
            {info.users.map((user) => (
              <div
                key={`${user.username}-${user.login_time ?? 0}`}
                className="flex items-center justify-between p-2 bg-surface-50 rounded border border-primary-700/10"
              >
                <span className="text-sm text-white font-medium">{user.username}</span>
                <div className="flex items-center gap-3 text-xs text-slate-500">
                  {user.domain && <span>{user.domain}</span>}
                  {user.login_time && (
                    <span className="font-mono">
                      {new Date(user.login_time * 1000).toLocaleString()}
                    </span>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Guest Network Interfaces */}
      {info.interfaces.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <Wifi className="h-3.5 w-3.5 text-primary-400" />
            Guest Interfaces
          </h3>
          <div className="space-y-2">
            {info.interfaces.map((iface) => (
              <div
                key={iface.name}
                className="p-2 bg-surface-50 rounded border border-primary-700/10"
              >
                <div className="flex items-center justify-between">
                  <span className="text-sm text-white font-medium font-mono">{iface.name}</span>
                  {iface.mac && (
                    <span className="text-[10px] text-slate-600 font-mono">{iface.mac}</span>
                  )}
                </div>
                {iface.ip_addresses.length > 0 && (
                  <div className="flex flex-wrap gap-1.5 mt-1">
                    {iface.ip_addresses.map((ip) => (
                      <span
                        key={ip}
                        className="text-xs px-1.5 py-0.5 bg-primary-500/10 text-primary-400 rounded font-mono"
                      >
                        {ip}
                      </span>
                    ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
