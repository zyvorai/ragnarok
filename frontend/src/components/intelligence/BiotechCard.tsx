// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { getBiotechSnapshot, getBiotechLabs } from "@/services/api";

export default function BiotechCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [labs, setLabs] = useState<Record<string, unknown>[]>([]);

  const refresh = useCallback(() => {
    void Promise.all([
      getBiotechSnapshot().then(setSnapshot).catch(() => null),
      getBiotechLabs().then(setLabs).catch(() => setLabs([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <div className="rounded-xl border border-emerald-900/40 bg-emerald-950/20 p-4 space-y-3">
      <h3 className="text-sm font-semibold text-white">Biotech compute (401–410)</h3>
      {snapshot && (
        <p className="text-xs text-slate-400">
          {String(snapshot.labs ?? 0)} labs · {String(snapshot.gpuSlots ?? 0)} GPU slots
        </p>
      )}
      <div className="space-y-1 text-xs text-slate-400">
        {labs.map((l) => (
          <div key={String(l.id)}>{String(l.name)} · {String(l.workloadType)}</div>
        ))}
      </div>
    </div>
  );
}
