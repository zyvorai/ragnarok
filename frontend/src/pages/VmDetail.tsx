import { useParams, useNavigate } from "react-router-dom";
import { useState, useEffect, useCallback } from "react";
import { RefreshCw } from "lucide-react";
import ConfirmDialog from "@/components/ConfirmDialog";
import VmActions from "@/components/vm/VmActions";
import VmOverviewTab from "@/components/vm/VmOverviewTab";
import VmMetricsTab from "@/components/vm/VmMetricsTab";
import VmNetworkTab from "@/components/vm/VmNetworkTab";
import VmStorageTab from "@/components/vm/VmStorageTab";
import VmConsole from "@/components/VmConsole";
import { useToastStore } from "@/stores/toast";
import { usePolling } from "@/hooks/usePolling";
import { getStatusDotColor } from "@/utils/vm";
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
import { MAX_CHART_POINTS } from "@/utils/format";
import type { VirtualMachine, Network, Volume } from "@/types";

const TABS = [
  { id: "overview", name: "Overview" },
  { id: "console", name: "Console" },
  { id: "metrics", name: "Metrics" },
  { id: "network", name: "Network" },
  { id: "storage", name: "Storage" },
] as const;

export default function VmDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const addToast = useToastStore((s) => s.addToast);

  const [vm, setVm] = useState<VirtualMachine | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState("overview");
  const [actionLoading, setActionLoading] = useState(false);

  // Snapshot/Clone dialog state
  const [showSnapshot, setShowSnapshot] = useState(false);
  const [showClone, setShowClone] = useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);
  const [inputName, setInputName] = useState("");

  // Tab data
  const [metricsData, setMetricsData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [metricsEstimated, setMetricsEstimated] = useState(false);
  const [networks, setNetworks] = useState<Network[]>([]);
  const [volumes, setVolumes] = useState<Volume[]>([]);

  const fetchVm = useCallback(async (vmId: string) => {
    try {
      setVm(await getVm(vmId));
    } catch {
      setError("Failed to fetch VM details");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (id) fetchVm(id);
  }, [id, fetchVm]);

  usePolling(
    () => { if (id) getVm(id).then(setVm).catch(() => {}); },
    10000,
    !!id,
  );

  // Fetch metrics data point and append to chart
  const fetchMetrics = useCallback(() => {
    if (!id) return;
    getVmMetrics(id).then((metrics) => {
      setError(null);
      setMetricsEstimated(!!metrics.is_estimated);
      const now = new Date();
      const point = {
        timestamp: now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
        cpu: metrics.cpu_usage_percent,
        memory: metrics.memory_total_bytes > 0
          ? (metrics.memory_usage_bytes / metrics.memory_total_bytes) * 100
          : 0,
      };
      setMetricsData((prev) => [...prev.slice(-(MAX_CHART_POINTS - 1)), point]);
    }).catch(() => setError("Failed to load metrics"));
  }, [id]);

  // Load tab-specific data on tab change
  useEffect(() => {
    if (activeTab === "metrics") fetchMetrics();
    if (activeTab === "network") getNetworks().then(setNetworks).catch(() => setNetworks([]));
    if (activeTab === "storage") getVolumes().then(setVolumes).catch(() => setVolumes([]));
  }, [activeTab, fetchMetrics]);

  // Auto-refresh metrics every 15s, tab-visibility aware
  usePolling(fetchMetrics, 15000, activeTab === "metrics" && !!id);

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

  const handleSnapshotOrClone = async (isSnapshot: boolean) => {
    if (!id || !inputName.trim()) return;
    const action = isSnapshot
      ? () => snapshotVm(id, inputName.trim()).then(() => {})
      : () => cloneVm(id, inputName.trim()).then(() => {});
    const successMsg = isSnapshot
      ? `Snapshot "${inputName}" created`
      : `VM cloned as "${inputName}"`;
    const errorMsg = isSnapshot ? "Failed to create snapshot" : "Failed to clone VM";

    await handleAction(action, successMsg, errorMsg);
    setShowSnapshot(false);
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

  return (
    <div>
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-3xl font-bold text-white">{vm.name}</h2>
          <div className="flex items-center gap-2 mt-1">
            <span className={`h-2.5 w-2.5 rounded-full ${getStatusDotColor(vm.status)}`} />
            <span className="text-slate-400 capitalize">{vm.status}</span>
            <span className="text-slate-600">|</span>
            <span className="text-slate-400">{vm.namespace}</span>
          </div>
        </div>
        <VmActions
          vm={vm}
          actionLoading={actionLoading}
          onAction={handleAction}
          onStart={() => startVm(vm.id)}
          onStop={() => stopVm(vm.id)}
          onPause={() => pauseVm(vm.id)}
          onResume={() => resumeVm(vm.id)}
          onRestart={() => restartVm(vm.id)}
          onSnapshot={() => {
            setShowSnapshot(true);
            setShowClone(false);
            setInputName(`${vm.name}-snap-${Date.now()}`);
          }}
          onClone={() => {
            setShowClone(true);
            setShowSnapshot(false);
            setInputName(`${vm.name}-clone`);
          }}
          onDelete={() => setShowDeleteConfirm(true)}
        />
      </div>

      {error && (
        <div className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400" role="alert">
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
            <label htmlFor="action-name" className="text-slate-400 text-sm">Name:</label>
            <input
              id="action-name"
              type="text"
              value={inputName}
              onChange={(e) => setInputName(e.target.value)}
              className="flex-1 max-w-md px-3 py-1.5 bg-slate-700 border border-slate-600 rounded text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500"
            />
            <button
              onClick={() => handleSnapshotOrClone(showSnapshot)}
              disabled={actionLoading || !inputName.trim()}
              className="px-4 py-1.5 bg-primary-600 text-white rounded hover:bg-primary-700 disabled:opacity-50 text-sm"
            >
              {actionLoading ? "Working..." : showSnapshot ? "Create Snapshot" : "Clone"}
            </button>
            <button
              onClick={() => { setShowSnapshot(false); setShowClone(false); }}
              className="px-4 py-1.5 bg-slate-700 text-white rounded hover:bg-slate-600 text-sm"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {/* Tabs */}
      <div className="mb-6">
        <div className="flex gap-4 border-b border-slate-700" role="tablist">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              id={`tab-${tab.id}`}
              role="tab"
              aria-selected={activeTab === tab.id}
              aria-controls={`panel-${tab.id}`}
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

      {/* Tab panels */}
      <div role="tabpanel" id={`panel-${activeTab}`} aria-labelledby={`tab-${activeTab}`}>
        {activeTab === "overview" && <VmOverviewTab vm={vm} />}
        {activeTab === "console" && id && <VmConsole vmId={id} />}
        {activeTab === "metrics" && <VmMetricsTab data={metricsData} isEstimated={metricsEstimated} />}
        {activeTab === "network" && <VmNetworkTab networks={networks} />}
        {activeTab === "storage" && <VmStorageTab volumes={volumes} />}
      </div>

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
