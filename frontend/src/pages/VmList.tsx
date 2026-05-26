// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useMemo, useCallback } from "react";
import { Link } from "react-router-dom";
import { Play, Square, Trash2, RefreshCw, Search, Server } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { startVm, stopVm, deleteVm, bulkVmAction } from "@/services/api";
import ConfirmDialog from "@/components/ConfirmDialog";
import BulkActionBar from "@/components/vm/BulkActionBar";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { useToastStore } from "@/stores/toast";
import { useVmStore } from "@/stores/vm";
import { usePermissions } from "@/hooks/usePermissions";
import { usePolling } from "@/hooks/usePolling";
import { getStatusColor } from "@/utils/vm";
import type { VirtualMachine } from "@/types";

const STATUS_FILTERS = ["all", "running", "stopped", "starting", "failed"] as const;
type StatusFilter = (typeof STATUS_FILTERS)[number];

export default function VmList() {
  const { vms, total, page, totalPages, loading, error: storeError, fetchVms } = useVmStore();
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionLoading, setActionLoading] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>(() => {
    const saved = localStorage.getItem("ragnarok-vm-status-filter");
    return STATUS_FILTERS.includes(saved as StatusFilter) ? (saved as StatusFilter) : "all";
  });
  const [deleteTarget, setDeleteTarget] = useState<VirtualMachine | null>(null);
  const [selectedVms, setSelectedVms] = useState<Set<string>>(new Set());
  const [bulkLoading, setBulkLoading] = useState(false);
  const [bulkConfirm, setBulkConfirm] = useState<string | null>(null);
  const [currentPage, setCurrentPage] = useState(1);
  const perPage = 50;
  const addToast = useToastStore((s) => s.addToast);
  const { canDeleteVm, canWriteVm } = usePermissions();
  const error = actionError || storeError;

  const pollVms = useCallback(() => {
    fetchVms({ page: currentPage, per_page: perPage }).then(() => {
      setSelectedVms(prev => {
        const currentIds = new Set(useVmStore.getState().vms.map((vm) => vm.id));
        const filtered = new Set([...prev].filter(id => currentIds.has(id)));
        return filtered.size === prev.size ? prev : filtered;
      });
    });
  }, [fetchVms, currentPage]);
  usePolling(pollVms, 10000);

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

  const showNamespaceColumn = useMemo(() => {
    const ns = new Set(vms.map((vm) => vm.namespace));
    return ns.size > 1;
  }, [vms]);

  const handleStart = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await startVm(vm.id);
      addToast(`${vm.name} is starting`, "success");
      await fetchVms(undefined, true);
    } catch (err: unknown) {
      const detail = (err as { response?: { data?: { message?: string } }; message?: string })?.response?.data?.message
        || (err as { message?: string })?.message || "Unknown error";
      addToast(`Failed to start "${vm.name}": ${detail}`, "error");
    } finally {
      setActionLoading(null);
    }
  };

  const handleStop = async (vm: VirtualMachine) => {
    setActionLoading(vm.id);
    try {
      await stopVm(vm.id);
      addToast(`${vm.name} is stopping`, "success");
      await fetchVms(undefined, true);
    } catch (err: unknown) {
      const detail = (err as { response?: { data?: { message?: string } }; message?: string })?.response?.data?.message
        || (err as { message?: string })?.message || "Unknown error";
      addToast(`Failed to stop "${vm.name}": ${detail}`, "error");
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
      await fetchVms(undefined, true);
    } catch (err: unknown) {
      const detail = (err as { response?: { data?: { message?: string } }; message?: string })?.response?.data?.message
        || (err as { message?: string })?.message || "Unknown error";
      addToast(`Failed to delete "${deleteTarget.name}": ${detail}`, "error");
    } finally {
      setActionLoading(null);
    }
  };


  const handleBulkAction = async (action: string) => {
    if (action === "delete") {
      setBulkConfirm(action);
      return;
    }
    executeBulkAction(action);
  };

  const executeBulkAction = async (action: string) => {
    setBulkLoading(true);
    setBulkConfirm(null);
    try {
      const result = await bulkVmAction({ vm_ids: Array.from(selectedVms), action });
      addToast(`${result.succeeded}/${result.total} VMs ${action}ed successfully`, result.failed > 0 ? "error" : "success");
      setSelectedVms(new Set());
      await fetchVms(undefined, true);
    } catch {
      addToast(`Failed to ${action} VMs`, "error");
    } finally {
      setBulkLoading(false);
    }
  };

  if (loading) {
    return <LoadingSpinner message="Loading virtual machines..." />;
  }

  return (
    <div className="animate-fade-in">
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-2xl font-bold text-white">Virtual Machines</h2>
          <p className="text-sm text-slate-500 mt-0.5">{vms.length} total</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={() => fetchVms(undefined, true)}
            className="p-2 text-slate-400 hover:text-primary-400 hover:bg-surface-100 rounded-md transition-colors"
            aria-label="Refresh VM list"
          >
            <RefreshCw className="h-4 w-4" />
          </button>
          {canWriteVm ? (
            <Link
              to="/vms/create"
              className="flex items-center gap-1.5 px-3 py-1.5 bg-primary-500 text-white text-sm rounded-md hover:bg-primary-600 transition-colors font-medium"
            >
              Create VM
            </Link>
          ) : null}
        </div>
      </div>

      {error && <ErrorAlert message={error} onDismiss={() => setActionError(null)} />}

      {/* Search and Filter Bar */}
      {vms.length > 0 && (
        <div className="flex items-center gap-3 mb-4">
          <div className="relative flex-1 max-w-sm">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-slate-500" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search VMs..."
              aria-label="Search virtual machines"
              className="w-full pl-9 pr-3 py-1.5 bg-surface-100 border border-primary-700/20 rounded-md text-sm text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500"
            />
          </div>
          <div className="flex items-center gap-1">
            {STATUS_FILTERS.map((s) => (
              <button
                key={s}
                onClick={() => {
                  setStatusFilter(s);
                  localStorage.setItem("ragnarok-vm-status-filter", s);
                }}
                aria-pressed={statusFilter === s}
                className={`px-2.5 py-1 text-xs rounded-md capitalize transition-colors ${
                  statusFilter === s
                    ? "bg-primary-500/20 text-primary-400 font-medium"
                    : "text-slate-500 hover:text-slate-300 hover:bg-surface-100"
                }`}
              >
                {s}
                {statusCounts[s] !== undefined && (
                  <span className="ml-1 opacity-60">
                    {statusCounts[s] || 0}
                  </span>
                )}
              </button>
            ))}
          </div>
        </div>
      )}

      {vms.length === 0 ? (
        <div className="bg-surface-100 rounded-lg p-12 border border-primary-700/20 text-center">
          <Server className="h-8 w-8 text-slate-600 mx-auto mb-3" />
          <p className="text-slate-400 text-sm mb-4">
            No virtual machines found
          </p>
          {canWriteVm ? (
            <Link
              to="/vms/create"
              className="px-3 py-1.5 bg-primary-500 text-white text-sm rounded-md hover:bg-primary-600 transition-colors"
            >
              Create your first VM
            </Link>
          ) : (
            <p className="text-xs text-slate-500">You need vm_write to create VMs.</p>
          )}
        </div>
      ) : filteredVms.length === 0 ? (
        <div className="bg-surface-100 rounded-lg p-12 border border-primary-700/20 text-center">
          <p className="text-slate-500 text-sm">
            No VMs match your search
          </p>
          <button
            onClick={() => {
              setSearch("");
              setStatusFilter("all");
            }}
            className="mt-3 px-3 py-1.5 bg-surface-50 text-slate-300 text-sm rounded-md hover:bg-surface-100 transition-colors"
          >
            Clear filters
          </button>
        </div>
      ) : (
        <>
        <div className="md:hidden space-y-3 mb-4">
          {filteredVms.map((vm) => (
            <div key={vm.id} className="glass-card rounded-lg p-4 border border-primary-700/20">
              <Link to={`/vms/${vm.id}`} className="text-white font-medium">
                {vm.name}
              </Link>
              <p className="text-xs text-slate-500 font-mono">{vm.namespace}</p>
              <p className={`text-xs capitalize mt-1 ${getStatusColor(vm.status)}`}>{vm.status}</p>
              <p className="text-xs text-slate-500 mt-1">{vm.cpu} CPU · {vm.memory}</p>
              <div className="flex gap-2 mt-3">
                {vm.status === "stopped" && (
                  <button type="button" onClick={() => handleStart(vm)} className="text-xs text-green-400">
                    Start
                  </button>
                )}
                {vm.status === "running" && (
                  <button type="button" onClick={() => handleStop(vm)} className="text-xs text-amber-400">
                    Stop
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
        <div className="glass-card rounded-lg overflow-hidden hidden md:block">
          <table className="w-full">
            <thead>
              <tr className="border-b border-primary-700/20 bg-surface-200/50">
                <th scope="col" className="px-2 py-2.5 w-10">
                  <input
                    type="checkbox"
                    aria-label="Select all VMs"
                    checked={selectedVms.size === filteredVms.length && filteredVms.length > 0}
                    onChange={(e) => {
                      if (e.target.checked) {
                        setSelectedVms(new Set(filteredVms.map(v => v.id)));
                      } else {
                        setSelectedVms(new Set());
                      }
                    }}
                    className="rounded border-primary-700/30 bg-surface-50 text-primary-500 focus:ring-primary-500/50"
                  />
                </th>
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  Name
                </th>
                {showNamespaceColumn && (
                  <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                    Namespace
                  </th>
                )}
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  Status
                </th>
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  CPU
                </th>
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  Memory
                </th>
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  IP Address
                </th>
                <th scope="col" className="px-4 py-2.5 text-left text-[10px] font-medium text-primary-400/70 uppercase tracking-widest">
                  Actions
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-primary-700/10">
              {filteredVms.map((vm) => (
                <tr
                  key={vm.id}
                  className="table-row-hover group"
                >
                  <td className="px-2 py-2.5 w-10">
                    <input
                      type="checkbox"
                      aria-label={`Select VM ${vm.name}`}
                      checked={selectedVms.has(vm.id)}
                      onChange={(e) => {
                        const next = new Set(selectedVms);
                        if (e.target.checked) next.add(vm.id);
                        else next.delete(vm.id);
                        setSelectedVms(next);
                      }}
                      className="rounded border-primary-700/30 bg-surface-50 text-primary-500 focus:ring-primary-500/50"
                    />
                  </td>
                  <td className="px-4 py-2.5 whitespace-nowrap">
                    <Link
                      to={`/vms/${vm.id}`}
                      className="text-sm text-slate-200 hover:text-primary-400 font-medium transition-colors"
                    >
                      {vm.name}
                    </Link>
                    {!showNamespaceColumn && (
                      <span className="block text-[10px] text-slate-600 font-mono">{vm.namespace}</span>
                    )}
                  </td>
                  {showNamespaceColumn && (
                    <td className="px-4 py-2.5 whitespace-nowrap text-xs text-slate-400 font-mono">
                      {vm.namespace}
                    </td>
                  )}
                  <td className="px-4 py-2.5 whitespace-nowrap">
                    <span className="flex items-center gap-2" title={vm.state_intelligence?.reason}>
                      <span className={`status-dot-${vm.status === 'running' ? 'running' : vm.status === 'failed' ? 'failed' : vm.status === 'starting' ? 'starting' : 'stopped'}`} />
                      <span className={`text-xs font-medium capitalize ${getStatusColor(vm.status)}`}>
                        {vm.status}
                      </span>
                    </span>
                  </td>
                  <td className="px-4 py-2.5 whitespace-nowrap text-xs text-cpu font-mono">
                    {vm.cpu} cores
                  </td>
                  <td className="px-4 py-2.5 whitespace-nowrap text-xs text-memory font-mono">
                    {vm.memory}
                  </td>
                  <td className="px-4 py-2.5 whitespace-nowrap text-xs text-network font-mono">
                    {vm.ip_address || "—"}
                  </td>
                  <td className="px-4 py-2.5 whitespace-nowrap">
                    <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 focus-within:opacity-100 transition-opacity">
                      {vm.status !== "running" ? (
                        <button
                          onClick={() => handleStart(vm)}
                          disabled={actionLoading === vm.id}
                          className="p-1.5 text-success hover:bg-success/10 rounded transition-colors disabled:opacity-50"
                          aria-label={`Start ${vm.name}`}
                        >
                          <Play className="h-3.5 w-3.5" />
                        </button>
                      ) : (
                        <button
                          onClick={() => handleStop(vm)}
                          disabled={actionLoading === vm.id}
                          className="p-1.5 text-warning hover:bg-warning/10 rounded transition-colors disabled:opacity-50"
                          aria-label={`Stop ${vm.name}`}
                        >
                          <Square className="h-3.5 w-3.5" />
                        </button>
                      )}
                      {canDeleteVm ? (
                        <button
                          onClick={() => setDeleteTarget(vm)}
                          disabled={actionLoading === vm.id}
                          className="p-1.5 text-danger hover:bg-danger/10 rounded transition-colors disabled:opacity-50"
                          aria-label={`Delete ${vm.name}`}
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      ) : null}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          {/* Pagination Controls */}
          {totalPages > 1 && (
            <div className="flex items-center justify-between px-4 py-3 border-t border-primary-700/20 text-sm">
              <span className="text-slate-500">
                Showing {((page - 1) * perPage) + 1}&ndash;{Math.min(page * perPage, total)} of {total}
              </span>
              <div className="flex items-center gap-2">
                <button
                  disabled={currentPage <= 1}
                  onClick={() => setCurrentPage((p) => Math.max(1, p - 1))}
                  className="px-3 py-1 text-xs bg-surface-50 text-slate-300 rounded hover:bg-surface-100 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
                >
                  Previous
                </button>
                <span className="text-slate-400 text-xs font-mono">
                  {page} / {totalPages}
                </span>
                <button
                  disabled={currentPage >= totalPages}
                  onClick={() => setCurrentPage((p) => Math.min(totalPages, p + 1))}
                  className="px-3 py-1 text-xs bg-surface-50 text-slate-300 rounded hover:bg-surface-100 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
                >
                  Next
                </button>
              </div>
            </div>
          )}
        </div>
        </>
      )}

      {selectedVms.size > 0 && (
        <BulkActionBar
          selectedCount={selectedVms.size}
          selectedIds={Array.from(selectedVms)}
          onAction={handleBulkAction}
          onClear={() => setSelectedVms(new Set())}
          loading={bulkLoading}
          canDelete={canDeleteVm}
          canWrite={canWriteVm}
        />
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

      <ConfirmDialog
        open={!!bulkConfirm}
        title={`Bulk ${bulkConfirm}`}
        message={`Are you sure you want to ${bulkConfirm} ${selectedVms.size} virtual machines? This action cannot be undone.`}
        confirmLabel={bulkConfirm || "Confirm"}
        destructive
        onConfirm={() => executeBulkAction(bulkConfirm!)}
        onCancel={() => setBulkConfirm(null)}
      />
    </div>
  );
}
