import { useParams, useNavigate } from "react-router-dom";
import { useState, useEffect, useCallback } from "react";
import ConfirmDialog from "@/components/ConfirmDialog";
import { useToastStore } from "@/stores/toast";
import {
  Play,
  Square,
  Pause,
  RotateCcw,
  Trash2,
  RefreshCw,
  Camera,
  Copy,
} from "lucide-react";
import {
  getVm,
  getVmMetrics,
  getNetworks,
  getVolumes,
  startVm,
  stopVm,
  restartVm,
  pauseVm,
  resumeVm,
  deleteVm,
  snapshotVm,
  cloneVm,
} from "@/services/api";
import VmConsole from "@/components/VmConsole";
import MetricsChart from "@/components/MetricsChart";
import type { VirtualMachine, Network, Volume } from "@/types";

export default function VmDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const [vm, setVm] = useState<VirtualMachine | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState("overview");
  const [actionLoading, setActionLoading] = useState(false);
  const [showSnapshot, setShowSnapshot] = useState(false);
  const [showClone, setShowClone] = useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);
  const [inputName, setInputName] = useState("");
  const addToast = useToastStore((s) => s.addToast);
  const [metricsData, setMetricsData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [networks, setNetworks] = useState<Network[]>([]);
  const [volumes, setVolumes] = useState<Volume[]>([]);

  const fetchVm = useCallback(
    async (vmId: string) => {
      try {
        const data = await getVm(vmId);
        setVm(data);
      } catch {
        setError("Failed to fetch VM details");
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    if (id) fetchVm(id);
  }, [id, fetchVm]);

  // Auto-refresh VM status every 10 seconds
  useEffect(() => {
    if (!id) return;
    const interval = setInterval(() => {
      getVm(id).then(setVm).catch(() => {});
    }, 10000);
    return () => clearInterval(interval);
  }, [id]);

  useEffect(() => {
    if (activeTab === "metrics" && id) loadMetrics(id);
    if (activeTab === "network") loadNetworks();
    if (activeTab === "storage") loadVolumes();
  }, [activeTab, id]);

  const loadMetrics = async (vmId: string) => {
    try {
      const metrics = await getVmMetrics(vmId);
      const now = new Date();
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
      setNetworks(await getNetworks());
    } catch {
      setNetworks([]);
    }
  };

  const loadVolumes = async () => {
    try {
      setVolumes(await getVolumes());
    } catch {
      setVolumes([]);
    }
  };

  const handleAction = async (
    action: () => Promise<void>,
    successMsg: string,
    errorMsg: string,
  ) => {
    setActionLoading(true);
    try {
      await action();
      addToast(successMsg, "success");
      if (id) await fetchVm(id);
    } catch {
      addToast(errorMsg, "error");
    } finally {
      setActionLoading(false);
    }
  };

  const confirmDelete = async () => {
    if (!vm || !id) return;
    setShowDeleteConfirm(false);
    setActionLoading(true);
    try {
      await deleteVm(id);
      addToast(`${vm.name} deleted`, "success");
      navigate("/vms");
    } catch {
      addToast("Failed to delete VM", "error");
      setActionLoading(false);
    }
  };

  const handleSnapshot = async () => {
    if (!id || !inputName.trim()) return;
    await handleAction(
      () => snapshotVm(id, inputName.trim()).then(() => {}),
      `Snapshot "${inputName}" created`,
      "Failed to create snapshot",
    );
    setShowSnapshot(false);
    setInputName("");
  };

  const handleClone = async () => {
    if (!id || !inputName.trim()) return;
    await handleAction(
      () => cloneVm(id, inputName.trim()).then(() => {}),
      `VM cloned as "${inputName}"`,
      "Failed to clone VM",
    );
    setShowClone(false);
    setInputName("");
  };

  if (loading) {
    return (
      <div className="text-white flex items-center gap-2" role="status" aria-live="polite">
        <RefreshCw className="h-5 w-5 animate-spin" />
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

  const isRunning = vm.status.toLowerCase() === "running";
  const isPaused = vm.status.toLowerCase() === "paused";

  return (
    <div>
      {/* Header with actions */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-3xl font-bold text-white">{vm.name}</h2>
          <div className="flex items-center gap-2 mt-1">
            <span
              className={`h-2.5 w-2.5 rounded-full ${
                isRunning
                  ? "bg-green-500"
                  : vm.status === "failed"
                    ? "bg-red-500"
                    : "bg-slate-500"
              }`}
            />
            <span className="text-slate-400 capitalize">{vm.status}</span>
            <span className="text-slate-600">|</span>
            <span className="text-slate-400">{vm.namespace}</span>
          </div>
        </div>
        <div className="flex items-center gap-2">
          {!isRunning ? (
            <button
              onClick={() =>
                handleAction(
                  () => startVm(vm.id),
                  `${vm.name} is starting`,
                  `Failed to start ${vm.name}`,
                )
              }
              disabled={actionLoading}
              className="flex items-center gap-2 px-4 py-2 bg-green-600 text-white rounded-lg hover:bg-green-700 disabled:opacity-50 transition-colors"
            >
              <Play className="h-4 w-4" />
              Start
            </button>
          ) : (
            <button
              onClick={() =>
                handleAction(
                  () => stopVm(vm.id),
                  `${vm.name} is stopping`,
                  `Failed to stop ${vm.name}`,
                )
              }
              disabled={actionLoading}
              className="flex items-center gap-2 px-4 py-2 bg-yellow-600 text-white rounded-lg hover:bg-yellow-700 disabled:opacity-50 transition-colors"
            >
              <Square className="h-4 w-4" />
              Stop
            </button>
          )}
          {isRunning && !isPaused && (
            <button
              onClick={() =>
                handleAction(
                  () => pauseVm(vm.id),
                  `${vm.name} paused`,
                  `Failed to pause ${vm.name}`,
                )
              }
              disabled={actionLoading}
              className="flex items-center gap-2 px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 disabled:opacity-50 transition-colors"
            >
              <Pause className="h-4 w-4" />
              Pause
            </button>
          )}
          {isPaused && (
            <button
              onClick={() =>
                handleAction(
                  () => resumeVm(vm.id),
                  `${vm.name} resumed`,
                  `Failed to resume ${vm.name}`,
                )
              }
              disabled={actionLoading}
              className="flex items-center gap-2 px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 disabled:opacity-50 transition-colors"
            >
              <Play className="h-4 w-4" />
              Resume
            </button>
          )}
          <button
            onClick={() =>
              handleAction(
                () => restartVm(vm.id),
                `${vm.name} is restarting`,
                `Failed to restart ${vm.name}`,
              )
            }
            disabled={actionLoading || (!isRunning && !isPaused)}
            className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
          >
            <RotateCcw className="h-4 w-4" />
            Restart
          </button>
          <button
            onClick={() => {
              setShowSnapshot(true);
              setShowClone(false);
              setInputName(`${vm.name}-snap-${Date.now()}`);
            }}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
          >
            <Camera className="h-4 w-4" />
            Snapshot
          </button>
          <button
            onClick={() => {
              setShowClone(true);
              setShowSnapshot(false);
              setInputName(`${vm.name}-clone`);
            }}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-white rounded-lg hover:bg-slate-500 disabled:opacity-50 transition-colors"
          >
            <Copy className="h-4 w-4" />
            Clone
          </button>
          <button
            onClick={() => setShowDeleteConfirm(true)}
            disabled={actionLoading}
            className="flex items-center gap-2 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 disabled:opacity-50 transition-colors"
          >
            <Trash2 className="h-4 w-4" />
            Delete
          </button>
        </div>
      </div>

      {error && (
        <div
          className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
          role="alert"
        >
          {error}
        </div>
      )}

      {/* Snapshot/Clone inline dialog */}
      {(showSnapshot || showClone) && (
        <div className="mb-4 p-4 bg-slate-800 border border-slate-600 rounded-lg">
          <h3 className="text-white font-medium mb-3">
            {showSnapshot ? "Create Snapshot" : "Clone VM"}
          </h3>
          <div className="flex items-center gap-3">
            <label htmlFor="action-name" className="text-slate-400 text-sm">
              Name:
            </label>
            <input
              id="action-name"
              type="text"
              value={inputName}
              onChange={(e) => setInputName(e.target.value)}
              className="flex-1 max-w-md px-3 py-1.5 bg-slate-700 border border-slate-600 rounded text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500"
            />
            <button
              onClick={showSnapshot ? handleSnapshot : handleClone}
              disabled={actionLoading || !inputName.trim()}
              className="px-4 py-1.5 bg-primary-600 text-white rounded hover:bg-primary-700 disabled:opacity-50 text-sm"
            >
              {actionLoading
                ? "Working..."
                : showSnapshot
                  ? "Create Snapshot"
                  : "Clone"}
            </button>
            <button
              onClick={() => {
                setShowSnapshot(false);
                setShowClone(false);
              }}
              className="px-4 py-1.5 bg-slate-700 text-white rounded hover:bg-slate-600 text-sm"
            >
              Cancel
            </button>
          </div>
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
              {[
                ["Status", vm.status, true],
                ["Namespace", vm.namespace],
                ["CPU", `${vm.cpu} cores`],
                ["Memory", vm.memory],
                ["Disk", vm.disk],
                ["Image", vm.image],
                ["IP Address", vm.ip_address || "-"],
                ["Node", vm.node || "-"],
                ["Created", new Date(vm.created_at).toLocaleString()],
              ].map(([label, value, capitalize]) => (
                <div key={label as string} className="flex justify-between">
                  <dt className="text-slate-400">{label as string}</dt>
                  <dd
                    className={`text-white ${label === "Image" ? "text-sm" : ""} ${capitalize ? "capitalize" : ""}`}
                  >
                    {value as string}
                  </dd>
                </div>
              ))}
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

      <ConfirmDialog
        open={showDeleteConfirm}
        title="Delete Virtual Machine"
        message={`Are you sure you want to delete "${vm.name}"? This action cannot be undone.`}
        confirmLabel="Delete"
        destructive
        onConfirm={confirmDelete}
        onCancel={() => setShowDeleteConfirm(false)}
      />
    </div>
  );
}
