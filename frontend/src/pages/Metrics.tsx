import { useState, useEffect } from "react";
import { RefreshCw } from "lucide-react";
import { getClusterMetrics } from "@/services/api";
import type { ClusterMetrics } from "@/types";

export default function Metrics() {
  const [metrics, setMetrics] = useState<ClusterMetrics | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchMetrics();
  }, []);

  const fetchMetrics = async () => {
    try {
      setError(null);
      const data = await getClusterMetrics();
      setMetrics(data);
    } catch {
      setError("Failed to load cluster metrics");
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="text-white flex items-center gap-2" role="status">
        <RefreshCw className="h-5 w-5 animate-spin" />
        Loading metrics...
      </div>
    );
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Cluster Metrics</h2>
        <button
          onClick={fetchMetrics}
          className="px-4 py-2 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition-colors"
          aria-label="Refresh metrics"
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

      {metrics && (
        <div className="space-y-6">
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <p className="text-slate-400 text-sm mb-1">Total VMs</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_vms}
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.running_vms} running
              </p>
            </div>
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <p className="text-slate-400 text-sm mb-1">CPU Cores</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_cpu_cores}
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.cpu_usage_percent.toFixed(1)}% utilized
              </p>
            </div>
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
              <p className="text-slate-400 text-sm mb-1">Memory</p>
              <p className="text-3xl font-bold text-white">
                {metrics.total_memory_gb} GB
              </p>
              <p className="text-slate-500 text-sm mt-1">
                {metrics.memory_usage_percent.toFixed(1)}% utilized
              </p>
            </div>
          </div>

          {/* Usage bars */}
          <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
            <h3 className="text-lg font-semibold text-white mb-4">
              Resource Utilization
            </h3>
            <div className="space-y-4">
              <div>
                <div className="flex justify-between text-sm mb-1">
                  <span className="text-slate-400">CPU Usage</span>
                  <span className="text-white">
                    {metrics.cpu_usage_percent.toFixed(1)}%
                  </span>
                </div>
                <div className="w-full bg-slate-700 rounded-full h-3">
                  <div
                    className={`h-3 rounded-full ${metrics.cpu_usage_percent > 80 ? "bg-red-500" : metrics.cpu_usage_percent > 60 ? "bg-yellow-500" : "bg-green-500"}`}
                    style={{
                      width: `${Math.min(metrics.cpu_usage_percent, 100)}%`,
                    }}
                  />
                </div>
              </div>
              <div>
                <div className="flex justify-between text-sm mb-1">
                  <span className="text-slate-400">Memory Usage</span>
                  <span className="text-white">
                    {metrics.memory_usage_percent.toFixed(1)}%
                  </span>
                </div>
                <div className="w-full bg-slate-700 rounded-full h-3">
                  <div
                    className={`h-3 rounded-full ${metrics.memory_usage_percent > 80 ? "bg-red-500" : metrics.memory_usage_percent > 60 ? "bg-yellow-500" : "bg-green-500"}`}
                    style={{
                      width: `${Math.min(metrics.memory_usage_percent, 100)}%`,
                    }}
                  />
                </div>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
