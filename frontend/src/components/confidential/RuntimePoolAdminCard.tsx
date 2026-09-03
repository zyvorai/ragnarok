// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useState } from "react";
import { Layers, Plus, Trash2 } from "lucide-react";
import { createRuntimePool, deleteRuntimePool } from "@/services/api";
import type { RuntimePoolEntry } from "@/types";
import { useConfirm } from "@/hooks/useConfirm";

interface Props {
  pools: RuntimePoolEntry[];
  onChanged: () => void;
}

export default function RuntimePoolAdminCard({ pools, onChanged }: Props) {
  const { confirm, confirmDialog } = useConfirm();
  const [name, setName] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const crdPools = pools.filter((p) => p.source === "crd");

  const handleCreate = async () => {
    setBusy(true);
    setError(null);
    try {
      await createRuntimePool({
        name: name.trim(),
        displayName: displayName.trim() || name.trim(),
        tee: "sev-snp",
        runtimeClass: "kata-clh-snp",
        workloadKind: "both",
        tenantRefs: [],
        gpu: false,
        firmwarePolicy: "measured-boot",
        securityProfiles: ["standard-confidential"],
        nodeSelector: { "node.kubernetes.io/sev-snp": "true" },
      });
      setName("");
      setDisplayName("");
      onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Create failed");
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (poolName: string) => {
    if (!(await confirm(`Delete runtime pool CRD ${poolName}?`, { destructive: true }))) return;
    setBusy(true);
    setError(null);
    try {
      await deleteRuntimePool(poolName);
      onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Delete failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="card-surface p-4">
      <h2 className="text-lg font-semibold text-white mb-1 flex items-center gap-2">
        <Layers className="h-5 w-5 text-primary-400" />
        Runtime pool admin
      </h2>
      <p className="text-sm text-slate-500 mb-4">Create or delete cluster RuntimePool CRDs (built-ins are read-only).</p>
      {error && <p className="text-sm text-[var(--ed-danger)] mb-3">{error}</p>}
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 mb-4">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="pool-name"
          className="input-field text-sm"
        />
        <input
          value={displayName}
          onChange={(e) => setDisplayName(e.target.value)}
          placeholder="Display name"
          className="input-field text-sm"
        />
      </div>
      <button
        type="button"
        disabled={busy || !name.trim()}
        onClick={() => void handleCreate()}
        className="inline-flex items-center gap-2 px-3 py-2 mb-4 rounded bg-primary-600 text-sm text-white disabled:opacity-50"
      >
        <Plus className="h-4 w-4" />
        Create CRD pool
      </button>
      <ul className="text-sm space-y-2">
        {crdPools.length === 0 ? (
          <li className="text-slate-500">No CRD pools — only built-in defaults listed elsewhere.</li>
        ) : (
          crdPools.map((p) => (
            <li key={p.spec.name} className="flex items-center justify-between gap-2 text-slate-300">
              <span>{p.spec.displayName || p.spec.name}</span>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleDelete(p.spec.name)}
                className="text-[var(--ed-danger)] hover:opacity-80"
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </li>
          ))
        )}
      </ul>
      {confirmDialog}
    </div>
  );
}
