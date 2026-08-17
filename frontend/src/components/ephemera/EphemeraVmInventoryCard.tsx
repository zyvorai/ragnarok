// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useImperativeHandle, useState, forwardRef } from "react";
import { RefreshCw, Timer, Trash2 } from "lucide-react";
import { deleteEphemeraVm, listEphemeraVms } from "@/services/api";
import type { EphemeraVm } from "@/types";

export interface EphemeraVmInventoryCardHandle {
  refresh: () => void;
}

function phaseClass(phase: string, deleting: boolean): string {
  if (deleting) return "border-amber-700/40 text-amber-300";
  switch (phase) {
    case "Running":
      return "border-emerald-700/40 text-emerald-300";
    case "Failed":
      return "border-red-700/40 text-red-300";
    default:
      return "border-slate-600/40 text-slate-400";
  }
}

const EphemeraVmInventoryCard = forwardRef<EphemeraVmInventoryCardHandle>((_props, ref) => {
  const [vms, setVms] = useState<EphemeraVm[]>([]);
  const [loading, setLoading] = useState(true);
  // deletionTimestamp isn't surfaced in the response today, so a VM we just
  // asked to delete is tracked locally as "Terminating" until it drops out
  // of the next list response (finalizer-gated delete is asynchronous —
  // never assume delete = gone immediately).
  const [deleting, setDeleting] = useState<Set<string>>(new Set());

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const rows = await listEphemeraVms();
      setVms(rows);
      setDeleting((prev) => {
        const stillPresent = new Set(rows.map((r) => `${r.namespace}/${r.name}`));
        const next = new Set<string>();
        prev.forEach((k) => {
          if (stillPresent.has(k)) next.add(k);
        });
        return next;
      });
    } catch {
      setVms([]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  useImperativeHandle(ref, () => ({ refresh: () => void load() }), [load]);

  const remove = async (vm: EphemeraVm) => {
    const key = `${vm.namespace}/${vm.name}`;
    setDeleting((prev) => new Set(prev).add(key));
    await deleteEphemeraVm(vm.namespace, vm.name);
    void load();
  };

  return (
    <div className="card-surface p-4 space-y-4">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-lg font-semibold text-white flex items-center gap-2">
          <Timer className="h-5 w-5 text-cyan-400" />
          Ephemera VMs
        </h2>
        <button
          type="button"
          onClick={() => void load()}
          className="p-1.5 rounded border border-primary-700/30 text-slate-400 hover:text-white"
        >
          <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
        </button>
      </div>

      {vms.length === 0 && !loading && (
        <p className="text-sm text-slate-500">No disposable VMs in the visible namespaces.</p>
      )}

      {vms.length > 0 && (
        <ul className="text-xs space-y-1">
          {vms.map((vm) => {
            const key = `${vm.namespace}/${vm.name}`;
            const isDeleting = deleting.has(key);
            return (
              <li
                key={key}
                className="flex items-center justify-between gap-2 py-1.5 border-b border-primary-700/10"
              >
                <span className="text-slate-300 min-w-0">
                  <span className="truncate">
                    {vm.namespace}/{vm.name}
                  </span>{" "}
                  <span className="text-slate-500">
                    ({vm.node} · {vm.backend})
                  </span>
                  {vm.error && <span className="block text-red-300 mt-0.5">{vm.error}</span>}
                </span>
                <span className="flex items-center gap-2 shrink-0">
                  <span
                    className={`text-[10px] px-1.5 py-0.5 rounded border ${phaseClass(vm.phase, isDeleting)}`}
                  >
                    {isDeleting ? "Terminating" : vm.phase}
                  </span>
                  <button
                    type="button"
                    onClick={() => void remove(vm)}
                    disabled={isDeleting}
                    className="text-red-400 hover:text-red-300 disabled:opacity-40"
                    title="Delete VM"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </span>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
});

EphemeraVmInventoryCard.displayName = "EphemeraVmInventoryCard";
export default EphemeraVmInventoryCard;
