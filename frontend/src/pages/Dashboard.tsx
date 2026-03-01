import { useState, useEffect, useCallback } from "react";
import { Link } from "react-router-dom";
import { Server, Activity, HardDrive, Network, RefreshCw } from "lucide-react";
import { getClusterMetrics, getVms } from "@/services/api";
import type { ClusterMetrics, VirtualMachine } from "@/types";

export default function Dashboard() {
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const [recentVms, setRecentVms] = useState<VirtualMachine[]>([]);
  const [error, setError] = useState<string | null>(null);

  const loadDashboard = useCallback(async () => {
    try {
      const [clusterMetrics, vmList] = await Promise.allSettled([
        getClusterMetrics(),
        getVms(),
      ]);
      if (clusterMetrics.status === "fulfilled")
        setMetrics(clusterMetrics.value);
      if (vmList.status === "fulfilled")
        setRecentVms(vmList.value.vms.slice(0, 8));
      setError(null);
    } catch {
      setError("Failed to load dashboard data");
    }
  }, []);

  useEffect(() => {
    loadDashboard();
  }, [loadDashboard]);

  // Auto-refresh every 15 seconds
  useEffect(() => {
    const interval = setInterval(loadDashboard, 15000);
    return () => clearInterval(interval);
  }, [loadDashboard]);

  const stats = [
    {
      name: "Total VMs",
      value: metrics?.total_vms?.toString() ?? "-",
      icon: Server,
      color: "bg-blue-500",
    },
    {
      name: "Running",
      value: metrics?.running_vms?.toString() ?? "-",
      icon: Activity,
      color: "bg-green-500",
    },
    {
      name: "CPU Usage",
      value: metrics ? `${metrics.cpu_usage_percent.toFixed(1)}%` : "-",
      icon: HardDrive,
      color: "bg-purple-500",
    },
    {
      name: "Memory Usage",
      value: metrics ? `${metrics.memory_usage_percent.toFixed(1)}%` : "-",
      icon: Network,
      color: "bg-orange-500",
    },
  ];

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Dashboard</h2>
        <button
          onClick={loadDashboard}
          className="px-4 py-2 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition-colors"
          aria-label="Refresh dashboard"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && (
        <div
          className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
          role="alert"
        >
          {error}
        </div>
      )}

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
        {stats.map((stat) => {
          const Icon = stat.icon;
          return (
            <div
              key={stat.name}
              className="bg-slate-800 rounded-lg p-6 border border-slate-700"
            >
              <div className="flex items-center justify-between">
                <div>
                  <p className="text-slate-400 text-sm">{stat.name}</p>
                  <p className="text-3xl font-bold text-white mt-2">
                    {stat.value}
                  </p>
                </div>
                <div className={`${stat.color} p-3 rounded-lg`}>
                  <Icon className="h-6 w-6 text-white" />
                </div>
              </div>
            </div>
          );
        })}
      </div>

      {/* Recent VMs */}
      <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-xl font-semibold text-white">
            Virtual Machines
          </h3>
          <Link
            to="/vms"
            className="text-sm text-primary-400 hover:text-primary-300"
          >
            View all
          </Link>
        </div>
        {recentVms.length === 0 ? (
          <p className="text-slate-400">No virtual machines found</p>
        ) : (
          <div className="space-y-2">
            {recentVms.map((vm) => (
              <Link
                key={vm.id}
                to={`/vms/${vm.id}`}
                className="flex items-center gap-3 p-3 bg-slate-700/50 rounded hover:bg-slate-700 transition-colors"
              >
                <div
                  className={`h-2 w-2 rounded-full ${
                    vm.status === "running"
                      ? "bg-green-500"
                      : vm.status === "stopped"
                        ? "bg-slate-500"
                        : vm.status === "failed"
                          ? "bg-red-500"
                          : "bg-blue-500"
                  }`}
                />
                <span className="text-slate-300 font-medium">{vm.name}</span>
                <span className="text-slate-500 text-sm capitalize">
                  {vm.status}
                </span>
                <span className="text-slate-500 text-sm ml-auto">
                  {vm.cpu} CPU / {vm.memory}
                </span>
                {vm.ip_address && (
                  <span className="text-slate-600 text-xs">
                    {vm.ip_address}
                  </span>
                )}
              </Link>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
