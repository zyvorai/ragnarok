// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useEffect, useState } from "react";
import { Store } from "lucide-react";
import { getCapacityMarketplace } from "@/services/api";
import type { CapacityMarketplace, ExplainableRecommendation } from "@/types";
import ExplainableCard from "@/components/intelligence/ExplainableCard";

export default function CapacityMarketplaceCard() {
  const [market, setMarket] = useState<CapacityMarketplace | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    getCapacityMarketplace()
      .then(setMarket)
      .catch(() => setMarket(null))
      .finally(() => setLoading(false));
  }, []);

  return (
    <div className="card-surface p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <Store className="h-5 w-5 text-emerald-400" />
        Capacity marketplace
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Advisory ranking of runtime pools by spare TEE/GPU capacity
      </p>
      {loading && <p className="text-sm text-slate-500 animate-pulse">Loading offers…</p>}
      {!loading && market && market.offers.length === 0 && (
        <p className="text-sm text-slate-500">No pool offers with capacity.</p>
      )}
      {market && market.offers.length > 0 && (
        <div className="space-y-2 mb-4 max-h-48 overflow-auto">
          {market.offers.map((o) => (
            <div
              key={o.poolName}
              className="flex flex-wrap items-center justify-between gap-2 text-sm card-surface px-2 py-1.5"
            >
              <div>
                <span className="text-white">{o.displayName}</span>
                <span className="text-slate-500 text-xs ml-2">{o.tee}</span>
                {o.gpu && <span className="text-violet-300 text-xs ml-1">GPU</span>}
              </div>
              <div className="text-xs text-slate-400">
                {o.readyNodes}/{o.availableNodes} ready · score {o.score.toFixed(0)}
              </div>
            </div>
          ))}
        </div>
      )}
      {market?.recommendations.map((rec: ExplainableRecommendation, i) => (
        <ExplainableCard key={i} rec={rec} />
      ))}
    </div>
  );
}
