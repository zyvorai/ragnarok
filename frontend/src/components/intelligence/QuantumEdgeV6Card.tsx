// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { getQuantumEdgeV6Snapshot, getQuantumEdgeV6Nodes } from "@/services/api";

export default function QuantumEdgeV6Card() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [nodes, setNodes] = useState<Record<string, unknown>[]>([]);

  const refresh = useCallback(() => {
    void Promise.all([
      getQuantumEdgeV6Snapshot().then(setSnapshot).catch(() => null),
      getQuantumEdgeV6Nodes().then(setNodes).catch(() => setNodes([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <div className="rounded-xl border border-violet-900/40 bg-violet-950/20 p-4 space-y-3">
      <h3 className="text-sm font-semibold text-white">Quantum edge v6 (741–750)</h3>
      {snapshot && (
        <p className="text-xs text-slate-400">
          {String(snapshot.nodes ?? 0)} nodes · {String(snapshot.pools ?? 0)} runtime pools
        </p>
      )}
      <div className="space-y-1 text-xs text-slate-400 max-h-32 overflow-y-auto">
        {nodes.map((n) => (
          <div key={String(n.id)} className="border-b border-violet-900/20 pb-1">
            {String(n.name)} · {String(n.qubitCapacity)} qubits · {String(n.edgeTier)}
          </div>
        ))}
      </div>
    </div>
  );
}
