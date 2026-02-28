import { useState, useEffect } from "react";
import { Link } from "react-router-dom";
import { Play, Square, Trash2, RefreshCw } from "lucide-react";
import { getVms, startVm, stopVm, deleteVm } from "@/services/api";
import type { VirtualMachine } from "@/types";

export default function VmList() {
  const [vms, setVms] = useState<VirtualMachine[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [actionLoading, setActionLoading] = useState<string | null>(null);

  useEffect(() => {
    fetchVms();
  }, []);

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

  const handleStart = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await startVm(vm.id);
      await fetchVms();
    } catch {
      setError(`Failed to start VM "${vm.name}"`);
    } finally {
      setActionLoading(null);
    }
  };

  const handleStop = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await stopVm(vm.id);
      await fetchVms();
    } catch {
      setError(`Failed to stop VM "${vm.name}"`);
    } finally {
      setActionLoading(null);
    }
  };

  const handleDelete = async (vm: VirtualMachine) => {
    if (!confirm(`Are you sure you want to delete VM "${vm.name}"?`)) return;
    setActionLoading(vm.id);
    try {
      await deleteVm(vm.id);
      await fetchVms();
    } catch {
      setError(`Failed to delete VM "${vm.name}"`);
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
      <div className="flex items-center justify-between mb-8">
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
              {vms.map((vm) => (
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
                        onClick={() => handleDelete(vm)}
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
    </div>
  );
}
