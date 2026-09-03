// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useCallback, useState } from "react";
import { Box, RefreshCw, Trash2 } from "lucide-react";
import {
  deleteKataWorkload,
  getKataCatalog,
  getKataInventory,
  getKataPreflight,
} from "@/services/api";
import type { KataCatalog, KataInventory, KataPreflight, KataPodRow } from "@/types";

interface Props {
  catalog: KataCatalog | null;
  inventory: KataInventory | null;
  preflight: KataPreflight | null;
}

export default function KataInventoryCard({
  catalog: initialCatalog,
  inventory: initialInventory,
  preflight: initialPreflight,
}: Props) {
  // Initialized from the page's bundle load; the refresh button and post-delete
  // refetch below re-fetch just these three (not the whole page bundle) and
  // override locally, same as before this card stopped self-fetching on mount.
  const [catalog, setCatalog] = useState<KataCatalog | null>(initialCatalog);
  const [inventory, setInventory] = useState<KataInventory | null>(initialInventory);
  const [preflight, setPreflight] = useState<KataPreflight | null>(initialPreflight);
  const [loading, setLoading] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [c, i, p] = await Promise.all([
        getKataCatalog().catch(() => null),
        getKataInventory().catch(() => null),
        getKataPreflight().catch(() => null),
      ]);
      setCatalog(c);
      setInventory(i);
      setPreflight(p);
    } finally {
      setLoading(false);
    }
  }, []);

  const remove = async (row: KataPodRow) => {
    await deleteKataWorkload(row.namespace, row.name);
    void load();
  };

  return (
    <div className="card-surface p-4 space-y-4">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-lg font-semibold text-white flex items-center gap-2">
          <Box className="h-5 w-5 text-[var(--ed-cyan)]" />
          Kata Containers
        </h2>
        <button
          type="button"
          onClick={() => void load()}
          className="p-1.5 rounded border border-primary-700/30 text-slate-400 hover:text-white"
        >
          <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
        </button>
      </div>

      {preflight && (
        <div
          className="text-xs rounded px-3 py-2 border"
          style={
            preflight.canRunKata
              ? {
                  borderColor: "color-mix(in srgb, var(--ed-success) 40%, transparent)",
                  background: "color-mix(in srgb, var(--ed-success) 12%, transparent)",
                  color: "var(--ed-success)",
                }
              : {
                  borderColor: "color-mix(in srgb, var(--ed-warning) 40%, transparent)",
                  background: "color-mix(in srgb, var(--ed-warning) 12%, transparent)",
                  color: "var(--ed-warning)",
                }
          }
        >
          <p className="font-medium">
            Preflight: {preflight.canRunKata ? "Ready" : "Not ready"} —{" "}
            {preflight.runtimeClassesReady} RuntimeClasses, CoCo{" "}
            {preflight.cocoInstalled ? "installed" : "missing"}
          </p>
          {preflight.notes.slice(0, 2).map((n) => (
            <p key={n} className="mt-1 text-slate-400">
              {n}
            </p>
          ))}
        </div>
      )}

      {inventory && (
        <div>
          <h3 className="text-xs font-semibold text-slate-400 uppercase mb-2">RuntimeClasses</h3>
          <div className="flex flex-wrap gap-1.5">
            {inventory.runtimeClasses.map((rc) => (
              <span
                key={rc.name}
                className="text-xs px-2 py-0.5 rounded border"
                style={
                  rc.present
                    ? { borderColor: "color-mix(in srgb, var(--ed-success) 40%, transparent)", color: "var(--ed-success)" }
                    : { borderColor: "var(--ed-border)", color: "var(--ed-ink-tertiary)" }
                }
                title={rc.handler ?? undefined}
              >
                {rc.name}
              </span>
            ))}
          </div>
        </div>
      )}

      {inventory && inventory.kataPods.length > 0 && (
        <div>
          <h3 className="text-xs font-semibold text-slate-400 uppercase mb-2">Kata workloads</h3>
          <ul className="text-xs space-y-1">
            {inventory.kataPods.map((row) => (
              <li
                key={`${row.namespace}/${row.name}`}
                className="flex items-center justify-between gap-2 py-1 border-b border-primary-700/10"
              >
                <span className="text-slate-300">
                  {row.namespace}/{row.name}{" "}
                  <span className="text-slate-500">({row.phase})</span>
                </span>
                <button
                  type="button"
                  onClick={() => void remove(row)}
                  className="text-[var(--ed-danger)] hover:opacity-80"
                  title="Delete pod"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}

      {catalog && (
        <div>
          <h3 className="text-xs font-semibold text-slate-400 uppercase mb-2">Hypervisors</h3>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
            {catalog.hypervisors.map((h) => (
              <div
                key={h.id}
                className="input-field text-xs py-1.5"
              >
                <p className="text-white font-medium">{h.name}</p>
                <p className="text-slate-500 capitalize">{h.ragnarokStatus}</p>
              </div>
            ))}
          </div>
          <a
            href={catalog.docsUrl}
            target="_blank"
            rel="noreferrer"
            className="inline-block mt-2 text-xs text-primary-400 hover:underline"
          >
            Kata docs
          </a>
        </div>
      )}
    </div>
  );
}
