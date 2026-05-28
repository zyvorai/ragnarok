// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { getHyperscaleV7Snapshot, getHyperscaleV7Clusters } from "@/services/api";

export default function HyperscaleV7Card() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [clusters, setClusters] = useState<Record<string, unknown>[]>([]);

  const refresh = useCallback(() => {
    void Promise.all([
      getHyperscaleV7Snapshot().then(setSnapshot).catch(() => null),
      getHyperscaleV7Clusters().then(setClusters).catch(() => setClusters([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <div className="rounded-xl border border-indigo-900/40 bg-indigo-950/20 p-4 space-y-3">
      <h3 className="text-sm font-semibold text-white">Hyperscale v7 (791–800)</h3>
      {snapshot && (
        <p className="text-xs text-slate-400">
          {String(snapshot.clusters ?? 0)} clusters · autoscale{" "}
          {snapshot.autoscale ? "linked" : "advisory"}
        </p>
      )}
      <div className="space-y-1 text-xs text-slate-400 max-h-32 overflow-y-auto">
        {clusters.map((c) => (
          <div key={String(c.id)} className="border-b border-indigo-900/20 pb-1">
            {String(c.name)} · {String(c.region)} · {String(c.nodeCount)} nodes
          </div>
        ))}
      </div>
    </div>
  );
}
