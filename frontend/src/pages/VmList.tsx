import { useState, useEffect, useMemo } from "react";
import { Link } from "react-router-dom";
import { Play, Square, Trash2, RefreshCw, Search } from "lucide-react";
import { getVms, startVm, stopVm, deleteVm } from "@/services/api";
import ConfirmDialog from "@/components/ConfirmDialog";
import { useToastStore } from "@/stores/toast";
import type { VirtualMachine } from "@/types";

const STATUS_FILTERS = ["all", "running", "stopped", "starting", "failed"] as const;
type StatusFilter = (typeof STATUS_FILTERS)[number];

export default function VmList() {
  const [vms, setVms] = useState<VirtualMachine[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [actionLoading, setActionLoading] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [deleteTarget, setDeleteTarget] = useState<VirtualMachine | null>(null);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    fetchVms();
  }, []);

  // Auto-refresh every 10 seconds
  useEffect(() => {
    const interval = setInterval(() => {
      if (!actionLoading) {
        getVms()
          .then((data) => setVms(data.vms))
          .catch(() => {});
      }
    }, 10000);
    return () => clearInterval(interval);
  }, [actionLoading]);

  const fetchVms = async () => {
    try {
      setError(null);
      const data = await getVms();
      setVms(data.vms);
    } catch {
      setError("Failed to fetch virtual machines. Is the backend running?");
    } finally {
      setLoading(false);
    }
  };

  const filteredVms = useMemo(() => {
    return vms.filter((vm) => {
      const matchesSearch =
        !search ||
        vm.name.toLowerCase().includes(search.toLowerCase()) ||
        vm.namespace.toLowerCase().includes(search.toLowerCase()) ||
        vm.ip_address?.includes(search) ||
        vm.image.toLowerCase().includes(search.toLowerCase());

      const matchesStatus =
        statusFilter === "all" || vm.status.toLowerCase() === statusFilter;

      return matchesSearch && matchesStatus;
    });
  }, [vms, search, statusFilter]);

  const statusCounts = useMemo(() => {
    const counts: Record<string, number> = { all: vms.length };
    for (const vm of vms) {
      const s = vm.status.toLowerCase();
      counts[s] = (counts[s] || 0) + 1;
    }
    return counts;
  }, [vms]);

  const handleStart = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await startVm(vm.id);
      addToast(`${vm.name} is starting`, "success");
      await fetchVms();
    } catch {
      addToast(`Failed to start "${vm.name}"`, "error");
    } finally {
      setActionLoading(null);
    }
  };

  const handleStop = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await stopVm(vm.id);
      addToast(`${vm.name} is stopping`, "success");
      await fetchVms();
    } catch {
      addToast(`Failed to stop "${vm.name}"`, "error");
    } finally {
      setActionLoading(null);
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    setActionLoading(deleteTarget.id);
    setDeleteTarget(null);
    try {
      await deleteVm(deleteTarget.id);
      addToast(`${deleteTarget.name} deleted`, "success");
      await fetchVms();
    } catch {
      addToast(`Failed to delete "${deleteTarget.name}"`, "error");
    } finally {
      setActionLoading(null);
    }
  };

  const getStatusColor = (status: string) => {
    switch (status.toLowerCase()) {
      case "running":
        return "bg-green-500";
      case "stopped":
        return "bg-slate-500";
      case "starting":
        return "bg-blue-500";
      case "failed":
        return "bg-red-500";
      default:
        return "bg-slate-500";
    }
  };

  if (loading) {
    return (
      <div
        className="text-white flex items-center gap-2"
        role="status"
        aria-live="polite"
      >
        <RefreshCw className="h-5 w-5 animate-spin" />
        Loading virtual machines...
      </div>
    );
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-3xl font-bold text-white">Virtual Machines</h2>
        <div className="flex items-center gap-3">
          <button
            onClick={fetchVms}
            className="px-4 py-2 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition-colors"
            aria-label="Refresh VM list"
          >
            <RefreshCw className="h-4 w-4" />
          </button>
          <Link
            to="/vms/create"
            className="px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
          >
            Create VM
          </Link>
        </div>
      </div>

      {error && (
        <div
          className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
          role="alert"
        >
          {error}
          <button onClick={() => setError(null)} className="ml-2 underline">
            Dismiss
          </button>
        </div>
      )}

      {/* Search and Filter Bar */}
      {vms.length > 0 && (
        <div className="flex items-center gap-4 mb-4">
          <div className="relative flex-1 max-w-md">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-slate-400" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search by name, namespace, IP, or image..."
              className="w-full pl-10 pr-4 py-2 bg-slate-700 border border-slate-600 rounded-lg text-white placeholder-slate-400 focus:outline-none focus:ring-2 focus:ring-primary-500"
            />
          </div>
          <div className="flex items-center gap-1">
            {STATUS_FILTERS.map((s) => (
              <button
                key={s}
                onClick={() => setStatusFilter(s)}
                className={`px-3 py-1.5 text-xs rounded-full capitalize transition-colors ${
                  statusFilter === s
                    ? "bg-primary-600 text-white"
                    : "bg-slate-700 text-slate-300 hover:bg-slate-600"
                }`}
              >
                {s}
                {statusCounts[s] !== undefined && (
                  <span className="ml-1 opacity-70">
                    ({statusCounts[s] || 0})
                  </span>
                )}
              </button>
            ))}
          </div>
        </div>
      )}

      {vms.length === 0 ? (
        <div className="bg-slate-800 rounded-lg p-12 border border-slate-700 text-center">
          <p className="text-slate-400 text-lg mb-4">
            No virtual machines found
          </p>
          <Link
            to="/vms/create"
            className="px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
          >
            Create your first VM
          </Link>
        </div>
      ) : filteredVms.length === 0 ? (
        <div className="bg-slate-800 rounded-lg p-12 border border-slate-700 text-center">
          <p className="text-slate-400 text-lg">
            No VMs match your search
          </p>
          <button
            onClick={() => {
              setSearch("");
              setStatusFilter("all");
            }}
            className="mt-3 px-4 py-2 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition-colors"
          >
            Clear filters
          </button>
        </div>
      ) : (
        <div className="bg-slate-800 rounded-lg border border-slate-700 overflow-hidden">
          <table className="w-full">
            <thead className="bg-slate-700/50">
              <tr>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  Name
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  Status
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  CPU
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  Memory
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  IP Address
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-slate-300 uppercase tracking-wider">
                  Actions
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-700">
              {filteredVms.map((vm) => (
                <tr
                  key={vm.id}
                  className="hover:bg-slate-700/30 transition-colors"
                >
                  <td className="px-6 py-4 whitespace-nowrap">
                    <Link
                      to={`/vms/${vm.id}`}
                      className="text-primary-400 hover:text-primary-300"
                    >
                      {vm.name}
                    </Link>
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap">
                    <span className="flex items-center gap-2">
                      <span
                        className={`h-2 w-2 rounded-full ${getStatusColor(vm.status)}`}
                      />
                      <span className="text-slate-300 capitalize">
                        {vm.status}
                      </span>
                    </span>
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-slate-300">
                    {vm.cpu} cores
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-slate-300">
                    {vm.memory}
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap text-slate-300">
                    {vm.ip_address || "-"}
                  </td>
                  <td className="px-6 py-4 whitespace-nowrap">
                    <div className="flex items-center gap-2">
                      {vm.status !== "running" ? (
                        <button
                          onClick={() => handleStart(vm)}
                          disabled={actionLoading === vm.id}
                          className="p-2 text-green-400 hover:text-green-300 hover:bg-slate-600 rounded transition-colors disabled:opacity-50"
                          aria-label={`Start ${vm.name}`}
                        >
                          <Play className="h-4 w-4" />
                        </button>
                      ) : (
                        <button
                          onClick={() => handleStop(vm)}
                          disabled={actionLoading === vm.id}
                          className="p-2 text-yellow-400 hover:text-yellow-300 hover:bg-slate-600 rounded transition-colors disabled:opacity-50"
                          aria-label={`Stop ${vm.name}`}
                        >
                          <Square className="h-4 w-4" />
                        </button>
                      )}
                      <button
                        onClick={() => setDeleteTarget(vm)}
                        disabled={actionLoading === vm.id}
                        className="p-2 text-red-400 hover:text-red-300 hover:bg-slate-600 rounded transition-colors disabled:opacity-50"
                        aria-label={`Delete ${vm.name}`}
                      >
                        <Trash2 className="h-4 w-4" />
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <ConfirmDialog
        open={!!deleteTarget}
        title="Delete Virtual Machine"
        message={`Are you sure you want to delete "${deleteTarget?.name}"? This action cannot be undone.`}
        confirmLabel="Delete"
        destructive
        onConfirm={confirmDelete}
        onCancel={() => setDeleteTarget(null)}
      />
    </div>
  );
}
