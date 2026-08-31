// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useMemo, useCallback, useEffect } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { Play, Square, Trash2, Search, Server, Cpu, Activity } from "lucide-react";
import EditorialPage from "@/components/editorial/EditorialPage";
import EditorialHero from "@/components/editorial/EditorialHero";
import SectionBand from "@/components/editorial/SectionBand";
import ProductSubnav from "@/components/editorial/ProductSubnav";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import { SkeletonPage } from "@/components/ui/Skeleton";
import EmptyState from "@/components/ui/EmptyState";
import { startVm, stopVm, deleteVm, bulkVmAction } from "@/services/api";
import ConfirmDialog from "@/components/ConfirmDialog";
import BulkActionBar from "@/components/vm/BulkActionBar";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { useToastStore } from "@/stores/toast";
import { useVmStore } from "@/stores/vm";
import { usePermissions } from "@/hooks/usePermissions";
import { usePolling } from "@/hooks/usePolling";
import { getStatusColor } from "@/utils/vm";
import { SURFACE_PANEL_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import type { VirtualMachine } from "@/types";

const STATUS_FILTERS = ["all", "running", "stopped", "starting", "failed"] as const;
type StatusFilter = (typeof STATUS_FILTERS)[number];

export default function VmList() {
  const { vms, total, page, totalPages, loading, error: storeError, fetchVms } = useVmStore();
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionLoading, setActionLoading] = useState<string | null>(null);
  const [searchParams] = useSearchParams();
  // Deep-link from CommandPalette's namespace results: /vms?namespace=foo
  // pre-fills the search box, reusing the existing name/namespace/ip/image
  // substring filter rather than a separate scoping mechanism.
  const [search, setSearch] = useState(() => searchParams.get("namespace") ?? "");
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

  // Debounced server-side search (backend/src/routes/vms.rs::list_vms) --
  // searches the whole scoped fleet, not just whichever page is loaded.
  const [debouncedSearch, setDebouncedSearch] = useState(search);
  useEffect(() => {
    const id = setTimeout(() => setDebouncedSearch(search), 300);
    return () => clearTimeout(id);
  }, [search]);
  useEffect(() => {
    setCurrentPage(1);
  }, [debouncedSearch]);

  const pollVms = useCallback(() => {
    return fetchVms({
      page: currentPage,
      per_page: perPage,
      search: debouncedSearch || undefined,
    }).then(() => {
      setSelectedVms(prev => {
        const currentIds = new Set(useVmStore.getState().vms.map((vm) => vm.id));
        const filtered = new Set([...prev].filter(id => currentIds.has(id)));
        return filtered.size === prev.size ? prev : filtered;
      });
    });
  }, [fetchVms, currentPage, debouncedSearch]);
  usePolling(pollVms, 10000);

  const filteredVms = useMemo(() => {
    return vms.filter(
      (vm) => statusFilter === "all" || vm.status.toLowerCase() === statusFilter,
    );
  }, [vms, statusFilter]);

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
    return <SkeletonPage />;
  }

  return (
    <EditorialPage>
      <ProductSubnav
        brand="VMs"
        brandTo="/vms"
        links={[
          { label: "Fleet", href: "#fleet" },
          { label: "Inventory", href: "#inventory" },
          { label: "Create", href: "/vms/create" },
        ]}
        cta={canWriteVm ? { label: "Create VM", to: "/vms/create" } : undefined}
      />
      <EditorialHero
        brand="Virtual Machines"
        title="Your fleet."
        lede={`${total || vms.length} total across namespaces. Provision, migrate, and operate from one place.`}
        actions={[
          ...(canWriteVm
            ? [{ label: "Create VM", to: "/vms/create", variant: "primary" as const }]
            : []),
          {
            label: "Refresh",
            onClick: () => {
              void fetchVms(undefined, true);
            },
            variant: "learn" as const,
          },
        ]}
      />

      <SectionBand id="fleet" align="left" variant="muted">
      {error && <ErrorAlert message={error} onDismiss={() => setActionError(null)} />}

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Total VMs"
          value={total || vms.length}
          hint={`${filteredVms.length} shown on this page`}
          icon={Server}
          tone="info"
        />
        <StatTile
          label="Running"
          value={statusCounts.running || 0}
          hint="Active workloads"
          icon={Activity}
          tone="success"
        />
        <StatTile
          label="Stopped"
          value={statusCounts.stopped || 0}
          hint="Powered off"
          icon={Server}
        />
        <StatTile
          label="Failed"
          value={statusCounts.failed || 0}
          hint={(statusCounts.starting || 0) > 0 ? `${statusCounts.starting} starting` : "Needs attention"}
          icon={Cpu}
          tone={(statusCounts.failed || 0) > 0 ? "danger" : "default"}
        />
      </div>

      {vms.length > 0 && (
        <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-center gap-3`}>
          <div className="relative max-w-sm flex-1">
            <Search className="absolute left-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-500" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search VMs..."
              aria-label="Search virtual machines"
              className="input-field w-full pl-9 pr-3 py-1.5 text-sm"
            />
          </div>
          <div className="flex flex-wrap items-center gap-1">
            {STATUS_FILTERS.map((s) => (
              <button
                key={s}
                type="button"
                onClick={() => {
                  setStatusFilter(s);
                  localStorage.setItem("ragnarok-vm-status-filter", s);
                }}
                aria-pressed={statusFilter === s}
                className={`tab-chip capitalize ${statusFilter === s ? "tab-chip-active" : ""}`}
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

      {vms.length === 0 && !debouncedSearch && statusFilter === "all" ? (
        <EmptyState
          icon={Server}
          title="No virtual machines found"
          description="Create your first VM to get started."
          action={
            canWriteVm ? (
              <Link
                to="/vms/create"
                className="rounded-md bg-primary-500 px-3 py-1.5 text-sm text-white transition-colors hover:bg-primary-600"
              >
                Create your first VM
              </Link>
            ) : (
              <p className="text-xs text-slate-500">You need vm_write to create VMs.</p>
            )
          }
        />
      ) : filteredVms.length === 0 ? (
        <EmptyState
          icon={Search}
          title="No matches"
          description="No VMs match your search."
          onClearFilters={() => {
            setSearch("");
            setStatusFilter("all");
          }}
        />
      ) : (
        <SectionCard
          id="inventory"
          title="VM inventory"
          description="Search, filter, and manage virtual machines in the cluster."
          icon={<Server className="h-4 w-4" />}
          badge={
            selectedVms.size > 0 ? (
              <span className="rounded-full bg-primary-500/20 px-2.5 py-0.5 text-[10px] font-semibold uppercase text-primary-300">
                {selectedVms.size} selected
              </span>
            ) : undefined
          }
        >
          <div className="mb-4 space-y-3 md:hidden">
            {filteredVms.length > 0 && (
              <label className="flex items-center gap-2 px-1 text-xs text-slate-400">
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
                  className="rounded border-slate-600 bg-slate-900 text-primary-500 focus:ring-primary-500/50"
                />
                Select all
              </label>
            )}
            {filteredVms.map((vm) => (
              <div key={vm.id} className="dash-card rounded-lg border border-primary-700/20 p-4">
                <div className="flex items-start gap-3">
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
                    className="mt-1 rounded border-slate-600 bg-slate-900 text-primary-500 focus:ring-primary-500/50"
                  />
                  <div className="min-w-0 flex-1">
                    <Link to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`} className="font-medium text-white">
                      {vm.name}
                    </Link>
                    <p className="font-mono text-xs text-slate-500">{vm.namespace}</p>
                    <p className={`mt-1 text-xs capitalize ${getStatusColor(vm.status)}`}>{vm.status}</p>
                    <p className="mt-1 text-xs text-slate-500">{vm.cpu} CPU · {vm.memory}</p>
                    <div className="mt-3 flex gap-3">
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
                      {canDeleteVm && (
                        <button
                          type="button"
                          onClick={() => setDeleteTarget(vm)}
                          className="text-xs text-danger"
                        >
                          Delete
                        </button>
                      )}
                    </div>
                  </div>
                </div>
              </div>
            ))}
          </div>
          <DataTableShell className="hidden md:block">
            <table className="w-full">
              <thead>
                <tr className="border-b border-slate-700/50">
                  <th scope="col" className="w-10 px-2 py-2.5">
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
                      className="rounded border-slate-600 bg-slate-900 text-primary-500 focus:ring-primary-500/50"
                    />
                  </th>
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                    Name
                  </th>
                  {showNamespaceColumn && (
                    <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                      Namespace
                    </th>
                  )}
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                    Status
                  </th>
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                    CPU
                  </th>
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                    Memory
                  </th>
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
                    IP Address
                  </th>
                  <th scope="col" className={`${TABLE_TH_CLASS} px-4 py-2.5`}>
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
                    <td className="w-10 px-2 py-2.5">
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
                        className="rounded border-slate-600 bg-slate-900 text-primary-500 focus:ring-primary-500/50"
                      />
                    </td>
                    <td className="whitespace-nowrap px-4 py-2.5">
                      <Link
                        to={`/vms/${encodeURIComponent(vm.namespace)}/${encodeURIComponent(vm.id)}`}
                        className="text-sm font-medium text-slate-200 transition-colors hover:text-primary-400"
                      >
                        {vm.name}
                      </Link>
                      {!showNamespaceColumn && (
                        <span className="block font-mono text-[10px] text-slate-600">{vm.namespace}</span>
                      )}
                    </td>
                    {showNamespaceColumn && (
                      <td className="whitespace-nowrap px-4 py-2.5 font-mono text-xs text-slate-400">
                        {vm.namespace}
                      </td>
                    )}
                    <td className="whitespace-nowrap px-4 py-2.5">
                      <span className="flex items-center gap-2" title={vm.state_intelligence?.reason}>
                        <span className={`status-dot-${vm.status === 'running' ? 'running' : vm.status === 'failed' ? 'failed' : vm.status === 'starting' ? 'starting' : 'stopped'}`} />
                        <span className={`text-xs font-medium capitalize ${getStatusColor(vm.status)}`}>
                          {vm.status}
                        </span>
                      </span>
                    </td>
                    <td className="whitespace-nowrap px-4 py-2.5 font-mono text-xs text-cpu">
                      {vm.cpu} core{vm.cpu !== 1 ? "s" : ""}
                    </td>
                    <td className="whitespace-nowrap px-4 py-2.5 font-mono text-xs text-memory">
                      {vm.memory}
                    </td>
                    <td className="whitespace-nowrap px-4 py-2.5 font-mono text-xs text-network">
                      {vm.ip_address || "—"}
                    </td>
                    <td className="whitespace-nowrap px-4 py-2.5">
                      <div className="flex items-center gap-1 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100">
                        {vm.status !== "running" ? (
                          <button
                            onClick={() => handleStart(vm)}
                            disabled={actionLoading === vm.id}
                            className="rounded p-1.5 text-success transition-colors hover:bg-success/10 disabled:opacity-50"
                            aria-label={`Start ${vm.name}`}
                          >
                            <Play className="h-3.5 w-3.5" />
                          </button>
                        ) : (
                          <button
                            onClick={() => handleStop(vm)}
                            disabled={actionLoading === vm.id}
                            className="rounded p-1.5 text-warning transition-colors hover:bg-warning/10 disabled:opacity-50"
                            aria-label={`Stop ${vm.name}`}
                          >
                            <Square className="h-3.5 w-3.5" />
                          </button>
                        )}
                        {canDeleteVm ? (
                          <button
                            onClick={() => setDeleteTarget(vm)}
                            disabled={actionLoading === vm.id}
                            className="rounded p-1.5 text-danger transition-colors hover:bg-danger/10 disabled:opacity-50"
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

            {totalPages > 1 && (
              <div className="flex items-center justify-between border-t border-primary-700/20 px-4 py-3 text-sm">
                <span className="text-slate-500">
                  Showing {((page - 1) * perPage) + 1}&ndash;{Math.min(page * perPage, total)} of {total}
                </span>
                <div className="flex items-center gap-2">
                  <button
                    disabled={currentPage <= 1}
                    onClick={() => setCurrentPage((p) => Math.max(1, p - 1))}
                    className="btn-secondary text-xs disabled:cursor-not-allowed disabled:opacity-40"
                  >
                    Previous
                  </button>
                  <span className="font-mono text-xs text-slate-400">
                    {page} / {totalPages}
                  </span>
                  <button
                    disabled={currentPage >= totalPages}
                    onClick={() => setCurrentPage((p) => Math.min(totalPages, p + 1))}
                    className="btn-secondary text-xs disabled:cursor-not-allowed disabled:opacity-40"
                  >
                    Next
                  </button>
                </div>
              </div>
            )}
          </DataTableShell>
        </SectionCard>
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
      </SectionBand>
    </EditorialPage>
  );
}
