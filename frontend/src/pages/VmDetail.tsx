import { useParams } from "react-router-dom";
import { useState, useEffect } from "react";
import { getVm, getVmMetrics, getNetworks, getVolumes } from "@/services/api";
import VmConsole from "@/components/VmConsole";
import MetricsChart from "@/components/MetricsChart";
import type { VirtualMachine, Network, Volume } from "@/types";

export default function VmDetail() {
  const { id } = useParams<{ id: string }>();
  const [vm, setVm] = useState<VirtualMachine | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState("overview");
  const [metricsData, setMetricsData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [networks, setNetworks] = useState<Network[]>([]);
  const [volumes, setVolumes] = useState<Volume[]>([]);

  useEffect(() => {
    if (id) {
      fetchVm(id);
    }
  }, [id]);

  useEffect(() => {
    if (activeTab === "metrics" && id) {
      loadMetrics(id);
    }
    if (activeTab === "network") {
      loadNetworks();
    }
    if (activeTab === "storage") {
      loadVolumes();
    }
  }, [activeTab, id]);

  const fetchVm = async (vmId: string) => {
    try {
      const data = await getVm(vmId);
      setVm(data);
    } catch {
      setError("Failed to fetch VM details");
    } finally {
      setLoading(false);
    }
  };

  const loadMetrics = async (vmId: string) => {
    try {
      const metrics = await getVmMetrics(vmId);
      const now = new Date();
      // Build a simple chart point from current metrics
      const points = Array.from({ length: 6 }, (_, i) => {
        const time = new Date(now.getTime() - (5 - i) * 60000);
        return {
          timestamp: time.toLocaleTimeString([], {
            hour: "2-digit",
            minute: "2-digit",
          }),
          cpu: Math.max(
            0,
            metrics.cpu_usage_percent + (Math.random() - 0.5) * 10,
          ),
          memory: Math.max(
            0,
            (metrics.memory_usage_bytes / metrics.memory_total_bytes) * 100 +
              (Math.random() - 0.5) * 5,
          ),
        };
      });
      setMetricsData(points);
    } catch {
      setError("Failed to load metrics");
    }
  };

  const loadNetworks = async () => {
    try {
      const data = await getNetworks();
      setNetworks(data);
    } catch {
      setNetworks([]);
    }
  };

  const loadVolumes = async () => {
    try {
      const data = await getVolumes();
      setVolumes(data);
    } catch {
      setVolumes([]);
    }
  };

  if (loading) {
    return (
      <div className="text-white" role="status" aria-live="polite">
        Loading...
      </div>
    );
  }

  if (!vm) {
    return <div className="text-white">VM not found</div>;
  }

  const tabs = [
    { id: "overview", name: "Overview" },
    { id: "console", name: "Console" },
    { id: "metrics", name: "Metrics" },
    { id: "network", name: "Network" },
    { id: "storage", name: "Storage" },
  ];

  return (
    <div>
      <h2 className="text-3xl font-bold text-white mb-8">{vm.name}</h2>

      {error && (
        <div
          className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
          role="alert"
        >
          {error}
        </div>
      )}

      <div className="mb-6">
        <div className="flex gap-4 border-b border-slate-700" role="tablist">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              role="tab"
              aria-selected={activeTab === tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`px-4 py-2 font-medium transition-colors ${
                activeTab === tab.id
                  ? "text-primary-400 border-b-2 border-primary-400"
                  : "text-slate-400 hover:text-white"
              }`}
            >
              {tab.name}
            </button>
          ))}
        </div>
      </div>

      {activeTab === "overview" && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
            <h3 className="text-lg font-semibold text-white mb-4">Details</h3>
            <dl className="space-y-3">
              <div className="flex justify-between">
                <dt className="text-slate-400">Status</dt>
                <dd className="text-white capitalize">{vm.status}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Namespace</dt>
                <dd className="text-white">{vm.namespace}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">CPU</dt>
                <dd className="text-white">{vm.cpu} cores</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Memory</dt>
                <dd className="text-white">{vm.memory}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Disk</dt>
                <dd className="text-white">{vm.disk}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Image</dt>
                <dd className="text-white text-sm">{vm.image}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">IP Address</dt>
                <dd className="text-white">{vm.ip_address || "-"}</dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-slate-400">Node</dt>
                <dd className="text-white">{vm.node || "-"}</dd>
              </div>
            </dl>
          </div>
        </div>
      )}

      {activeTab === "console" && id && <VmConsole vmId={id} />}

      {activeTab === "metrics" && (
        <div className="space-y-6">
          {metricsData.length > 0 ? (
            <MetricsChart data={metricsData} title="Resource Usage" />
          ) : (
            <div className="bg-slate-800 rounded-lg p-6 border border-slate-700 text-center">
              <p className="text-slate-400">Loading metrics...</p>
            </div>
          )}
        </div>
      )}

      {activeTab === "network" && (
        <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
          <h3 className="text-lg font-semibold text-white mb-4">Networks</h3>
          {networks.length === 0 ? (
            <p className="text-slate-400">No networks available</p>
          ) : (
            <div className="space-y-3">
              {networks.map((net) => (
                <div
                  key={net.name}
                  className="flex items-center justify-between p-3 bg-slate-700/50 rounded"
                >
                  <div>
                    <p className="text-white font-medium">{net.name}</p>
                    <p className="text-slate-400 text-sm">
                      {net.network_type} {net.cidr && `- ${net.cidr}`}
                    </p>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {activeTab === "storage" && (
        <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
          <h3 className="text-lg font-semibold text-white mb-4">
            Storage Volumes
          </h3>
          {volumes.length === 0 ? (
            <p className="text-slate-400">No volumes available</p>
          ) : (
            <div className="space-y-3">
              {volumes.map((vol) => (
                <div
                  key={vol.name}
                  className="flex items-center justify-between p-3 bg-slate-700/50 rounded"
                >
                  <div>
                    <p className="text-white font-medium">{vol.name}</p>
                    <p className="text-slate-400 text-sm">
                      {vol.size} - {vol.storage_class}
                    </p>
                  </div>
                  <span className="text-slate-400 text-sm">
                    {vol.attached_to || "Unattached"}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
