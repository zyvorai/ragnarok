// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useEffect, useState } from "react";
import { Cpu } from "lucide-react";
import { getFirmwareInventory } from "@/services/api";
import type { FirmwareInventory } from "@/types";
import DataTableShell from "@/components/ui/DataTableShell";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

export default function FirmwareInventoryCard() {
  const [inv, setInv] = useState<FirmwareInventory | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    void (async () => {
      setLoading(true);
      try {
        setInv(await getFirmwareInventory());
      } catch {
        setInv(null);
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  return (
    <div className={CARD_SURFACE_CLASS}>
      <div className="overview-section-header mb-3">
        <p className="section-label">Inventory</p>
        <h2 className="section-title flex items-center gap-2 !mt-0 !text-lg">
          <Cpu className="h-5 w-5 text-slate-400" />
          Firmware / TEE inventory
        </h2>
      </div>
      {loading ? (
        <p className="text-sm text-slate-500 animate-pulse">Loading…</p>
      ) : !inv ? (
        <p className="text-sm text-slate-500">Unavailable — check cluster connectivity.</p>
      ) : (
        <>
          <p className="text-sm text-slate-500 mb-3">
            {inv.snpNodes} SNP · {inv.tdxNodes} TDX · {inv.totalNodes} nodes
          </p>
          <DataTableShell className="max-h-48 overflow-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="text-slate-500 text-left border-b border-primary-700/20">
                  <th className="pb-1 pr-2">Node</th>
                  <th className="pb-1 pr-2">SNP</th>
                  <th className="pb-1 pr-2">Firmware</th>
                </tr>
              </thead>
              <tbody>
                {inv.nodes.slice(0, 20).map((n) => (
                  <tr key={n.node} className="border-b border-primary-700/10 text-slate-300">
                    <td className="py-1 pr-2">{n.node}</td>
                    <td className="py-1 pr-2">{n.sevSnp ? "yes" : "—"}</td>
                    <td className="py-1 pr-2 font-mono">{n.firmwareVersion ?? "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </DataTableShell>
        </>
      )}
    </div>
  );
}
