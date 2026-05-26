// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useParams, useNavigate } from "react-router-dom";
import { useState, useEffect, useCallback } from "react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ConfirmDialog from "@/components/ConfirmDialog";
import VmActions from "@/components/vm/VmActions";
import VmOverviewTab from "@/components/vm/VmOverviewTab";
import VmMetricsTab from "@/components/vm/VmMetricsTab";
import VmNetworkTab from "@/components/vm/VmNetworkTab";
import VmStorageTab from "@/components/vm/VmStorageTab";
import StateReasonBadge from "@/components/vm/StateReasonBadge";
import RootCausePanel from "@/components/vm/RootCausePanel";
import VmConsole from "@/components/VmConsole";
import HardwareEditor from "@/components/vm/HardwareEditor";
import VmTopologyGraph from "@/components/vm/VmTopologyGraph";
import ChangeHistoryPanel from "@/components/vm/ChangeHistoryPanel";
import DriftIndicator from "@/components/vm/DriftIndicator";
import MigrationPanel from "@/components/vm/MigrationPanel";
import MigrationRiskCard from "@/components/intelligence/MigrationRiskCard";
import CopilotPanel from "@/components/intelligence/CopilotPanel";
import DevModePanel from "@/components/vm/DevModePanel";
import GuestInfoPanel from "@/components/vm/GuestInfoPanel";
import NetworkDebugPanel from "@/components/vm/NetworkDebugPanel";
import StorageIntelligencePanel from "@/components/vm/StorageIntelligencePanel";
import VmEventsTab from "@/components/vm/VmEventsTab";
import VmSnapshotsPanel from "@/components/vm/VmSnapshotsPanel";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";
import ErrorAlert from "@/components/ui/ErrorAlert";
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
  migrateVm,
  getMigrations,
  createTemplateFromVm,
} from "@/services/api";
import { MAX_CHART_POINTS } from "@/utils/format";
import type { VirtualMachine, Network, Volume } from "@/types";

const TAB_GROUPS = [
  { id: "overview", label: "Overview", tabs: [{ id: "overview", name: "Overview" }] },
  { id: "console", label: "Console", tabs: [{ id: "console", name: "Console" }] },
  {
    id: "ops",
    label: "Operations",
    tabs: [
      { id: "hardware", name: "Hardware" },
      { id: "metrics", name: "Metrics" },
      { id: "network", name: "Network" },
      { id: "storage", name: "Storage" },
      { id: "events", name: "Events" },
    ],
  },
  {
    id: "debug",
    label: "Debug",
    tabs: [
      { id: "copilot", name: "Copilot" },
      { id: "diagnosis", name: "Diagnosis" },
      { id: "topology", name: "Topology" },
      { id: "changes", name: "Changes" },
      { id: "dev", name: "Developer" },
    ],
  },
] as const;

function groupForTab(tabId: string) {
  return TAB_GROUPS.find((g) => g.tabs.some((t) => t.id === tabId))?.id ?? "overview";
}

export default function VmDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const addToast = useToastStore((s) => s.addToast);
  const { canWriteVm, canDeleteVm, canMigrateVm } = usePermissions();

  const [vm, setVm] = useState<VirtualMachine | null>(null);
  const [loading, setLoading] = useState(true);
  const [vmError, setVmError] = useState<string | null>(null);
  const [metricsError, setMetricsError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState("overview");
  const [activeGroup, setActiveGroup] = useState("overview");
  const [actionLoading, setActionLoading] = useState(false);
  const [activeMigration, setActiveMigration] = useState<string | null>(null);

  // Snapshot/Clone dialog state
  const [showSnapshot, setShowSnapshot] = useState(false);
  const [showClone, setShowClone] = useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);
  const [showTemplateDialog, setShowTemplateDialog] = useState(false);
  const [templateName, setTemplateName] = useState("");
  const [inputName, setInputName] = useState("");

  // Tab data
  const [metricsData, setMetricsData] = useState<
    Array<{ timestamp: string; cpu: number; memory: number }>
  >([]);
  const [metricsEstimated, setMetricsEstimated] = useState(false);
  const [networks, setNetworks] = useState<Network[]>([]);
  const [volumes, setVolumes] = useState<Volume[]>([]);
  const [tabLoading, setTabLoading] = useState(false);

  const fetchVm = useCallback(async (vmId: string) => {
    try {
      setVm(await getVm(vmId));
    } catch {
      setVmError("Failed to fetch VM details");
    } finally {
      setLoading(false);
    }
  }, []);

  const checkMigration = useCallback(async () => {
    if (!id) return;
    try {
      const migrations = await getMigrations();
      const active = migrations.find(
        (m) =>
          m.vmi_name === vm?.name &&
          m.namespace === vm?.namespace &&
          !m.completed &&
          !m.failed,
      );
      setActiveMigration(active?.name || null);
    } catch {
      /* ignore */
    }
  }, [id, vm?.name]);

  useEffect(() => {
    if (id) fetchVm(id);
  }, [id, fetchVm]);

  const pollVm = useCallback(() => {
    if (id) {
      getVm(id).then((data) => {
        setVm(data);
        checkMigration();
      }).catch((err) => {
        console.warn("VM polling failed:", err?.message || err);
      });
    }
  }, [id, checkMigration]);

  usePolling(pollVm, 10000, !!id);

  // Fetch metrics data point and append to chart
  const fetchMetrics = useCallback(() => {
    if (!id) return;
    getVmMetrics(id).then((metrics) => {
      setMetricsError(null);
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
    }).catch(() => setMetricsError("Failed to load metrics"));
  }, [id]);

  // Load tab-specific data on tab change
  useEffect(() => {
    if (activeTab === "metrics") fetchMetrics();
    if (activeTab === "network") {
      setTabLoading(true);
      getNetworks({ per_page: 200 }).then((r) => setNetworks(r.items)).catch(() => setNetworks([])).finally(() => setTabLoading(false));
    }
    if (activeTab === "storage") {
      setTabLoading(true);
      getVolumes({ per_page: 200 }).then((r) => setVolumes(r.items)).catch(() => setVolumes([])).finally(() => setTabLoading(false));
    }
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

  const NAME_REGEX = /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/;

  const handleSnapshotOrClone = async (isSnapshot: boolean) => {
    if (!id || !inputName.trim()) return;
    if (!NAME_REGEX.test(inputName.trim())) {
      addToast("Name must be lowercase alphanumeric with hyphens, 1-63 characters", "error");
      return;
    }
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
    return <LoadingSpinner />;
  }

  if (!vm) {
    return (
      <ErrorAlert
        message={vmError || "VM not found. It may have been deleted or you may not have access."}
        onDismiss={() => navigate("/vms")}
      />
    );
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
            {vm.state_intelligence && (
              <StateReasonBadge stateIntelligence={vm.state_intelligence} compact />
            )}
            {id && <DriftIndicator vmId={id} />}
            <span className="text-slate-600">|</span>
            <span className="text-slate-400">{vm.namespace}</span>
          </div>
        </div>
        <div className="flex items-center gap-2">
          {canWriteVm ? (
            <button
              type="button"
              onClick={() => {
                setTemplateName(`${vm.name}-template`);
                setShowTemplateDialog(true);
              }}
              className="px-3 py-1.5 text-sm rounded-lg border border-primary-700/30 text-slate-300 hover:bg-surface-100"
            >
              Save as template
            </button>
          ) : null}
        <VmActions
          vm={vm}
          actionLoading={actionLoading}
          canWrite={canWriteVm}
          canDelete={canDeleteVm}
          canMigrate={canMigrateVm}
          onAction={handleAction}
          onStart={() => startVm(vm.id)}
          onStop={() => stopVm(vm.id)}
          onForceStop={() => stopVm(vm.id, true)}
          onPause={() => pauseVm(vm.id)}
          onResume={() => resumeVm(vm.id)}
          onRestart={() => restartVm(vm.id)}
          onMigrate={() => migrateVm(vm.id).then((m) => setActiveMigration(m.name))}
          onSnapshot={() => {
            setShowSnapshot(true);
            setShowClone(false);
            const ts = Date.now().toString().slice(-8);
            const maxPrefix = 63 - 6 - 8; // -snap- (6) + ts (8)
            const prefix = vm.name.slice(0, Math.max(1, maxPrefix));
            setInputName(`${prefix}-snap-${ts}`);
          }}
          onClone={() => {
            setShowClone(true);
            setShowSnapshot(false);
            const maxClonePrefix = 63 - 6; // "-clone" is 6 chars
            setInputName(`${vm.name.slice(0, Math.max(1, maxClonePrefix))}-clone`);
          }}
          onDelete={() => setShowDeleteConfirm(true)}
        />
        </div>
      </div>

      {showTemplateDialog && id && (
        <div className="mb-4 p-4 bg-surface-100 border border-primary-700/20 rounded-lg">
          <h3 className="text-white font-medium mb-2">Save as template</h3>
          <div className="flex gap-2">
            <input
              value={templateName}
              onChange={(e) => setTemplateName(e.target.value)}
              className="flex-1 px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-white text-sm"
            />
            <button
              type="button"
              disabled={!templateName.trim() || actionLoading}
              onClick={async () => {
                setActionLoading(true);
                try {
                  await createTemplateFromVm(id, { name: templateName.trim() });
                  addToast(`Template "${templateName}" created`, "success");
                  setShowTemplateDialog(false);
                } catch {
                  addToast("Failed to save template", "error");
                } finally {
                  setActionLoading(false);
                }
              }}
              className="px-4 py-1.5 bg-primary-500 text-white rounded text-sm disabled:opacity-50"
            >
              Save
            </button>
            <button
              type="button"
              onClick={() => setShowTemplateDialog(false)}
              className="px-4 py-1.5 text-slate-400 text-sm"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {vm && id && canMigrateVm && !activeMigration && (
        <MigrationRiskCard vmId={id} />
      )}

      {activeMigration && vm && (
        <MigrationPanel
          vmId={vm.id}
          vmName={vm.name}
          vmNamespace={vm.namespace}
          onMigrationComplete={() => {
            setActiveMigration(null);
            if (id) fetchVm(id);
          }}
        />
      )}

      {vmError && <ErrorAlert message={vmError} onDismiss={() => setVmError(null)} />}

      {/* Snapshot/Clone inline dialog */}
      {(showSnapshot || showClone) && (
        <div className="mb-4 p-4 bg-surface-100 border border-primary-700/20 rounded-lg">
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
              className="flex-1 max-w-md px-3 py-1.5 bg-surface-50 border border-primary-700/20 rounded text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50"
            />
            <button
              onClick={() => handleSnapshotOrClone(showSnapshot)}
              disabled={actionLoading || !inputName.trim()}
              className="px-4 py-1.5 bg-primary-500 text-white rounded hover:bg-primary-600 disabled:opacity-50 text-sm"
            >
              {actionLoading ? "Working..." : showSnapshot ? "Create Snapshot" : "Clone"}
            </button>
            <button
              onClick={() => { setShowSnapshot(false); setShowClone(false); }}
              className="px-4 py-1.5 bg-surface-50 text-white rounded hover:bg-surface-100 text-sm"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {/* Tab groups */}
      <div className="mb-4 flex flex-wrap gap-2">
        {TAB_GROUPS.map((g) => (
          <button
            key={g.id}
            type="button"
            onClick={() => {
              setActiveGroup(g.id);
              setActiveTab(g.tabs[0].id);
            }}
            className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
              activeGroup === g.id
                ? "bg-primary-500/20 text-primary-300 border border-primary-500/40"
                : "text-slate-400 hover:text-white bg-surface-100 border border-transparent"
            }`}
          >
            {g.label}
          </button>
        ))}
      </div>
      <div className="mb-6">
        <div className="flex gap-2 overflow-x-auto border-b border-primary-700/20 pb-px" role="tablist">
          {TAB_GROUPS.find((g) => g.id === activeGroup)?.tabs.map((tab) => (
            <button
              key={tab.id}
              id={`tab-${tab.id}`}
              role="tab"
              aria-selected={activeTab === tab.id}
              aria-controls={`panel-${tab.id}`}
              onClick={() => {
                setActiveTab(tab.id);
                setActiveGroup(groupForTab(tab.id));
              }}
              className={`px-3 py-2 text-sm font-medium whitespace-nowrap transition-colors ${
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
        {activeTab === "overview" && (
          <>
            <VmOverviewTab vm={vm} />
            {id && <div className="mt-6"><GuestInfoPanel vmId={id} /></div>}
          </>
        )}
        {activeTab === "console" && id && <VmConsole vmId={id} vmName={vm?.name} />}
        {activeTab === "hardware" && id && <HardwareEditor vmId={id} />}
        {activeTab === "metrics" && (
          <>
            {metricsError && <ErrorAlert message={metricsError} onDismiss={() => setMetricsError(null)} />}
            <VmMetricsTab data={metricsData} isEstimated={metricsEstimated} />
          </>
        )}
        {activeTab === "network" && (
          tabLoading ? <LoadingSpinner /> : (
            <>
              <VmNetworkTab networks={networks} />
              {id && <div className="mt-6"><NetworkDebugPanel vmId={id} /></div>}
            </>
          )
        )}
        {activeTab === "storage" && (
          tabLoading ? <LoadingSpinner /> : (
            <>
              <VmStorageTab volumes={volumes} />
              {id && (
                <>
                  <div className="mt-6">
                    <VmSnapshotsPanel vmId={id} />
                  </div>
                  <div className="mt-6">
                    <StorageIntelligencePanel vmId={id} />
                  </div>
                </>
              )}
            </>
          )
        )}
        {activeTab === "events" && id && <VmEventsTab vmId={id} />}
        {activeTab === "copilot" && id && (
          <div className="max-w-2xl">
            <CopilotPanel vmId={id} placeholder={`Why is ${vm.name} slow or unhealthy?`} />
          </div>
        )}
        {activeTab === "diagnosis" && id && <RootCausePanel vmId={id} />}
        {activeTab === "topology" && id && <VmTopologyGraph vmId={id} />}
        {activeTab === "changes" && id && <ChangeHistoryPanel vmId={id} />}
        {activeTab === "dev" && id && <DevModePanel vmId={id} />}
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
