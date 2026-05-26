// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { RefreshCw } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { getNetworks } from "@/services/api";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import type { Network } from "@/types";

export default function Networks() {
  const [networks, setNetworks] = useState<Network[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchNetworks = useCallback(async () => {
    try {
      setError(null);
      const data = await getNetworks({ per_page: 200 });
      setNetworks(data.items);
    } catch {
      setError("Failed to load networks");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchNetworks();
  }, [fetchNetworks]);

  usePolling(fetchNetworks, 15000);

  if (loading) {
    return <LoadingSpinner message="Loading networks..." />;
  }

  return (
    <div>
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-3xl font-bold text-white">Networks</h2>
        <button
          onClick={fetchNetworks}
          className="px-4 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 transition-colors"
          aria-label="Refresh networks"
        >
          <RefreshCw className="h-4 w-4" />
        </button>
      </div>

      {error && <ErrorAlert message={error} />}

      {networks.length === 0 ? (
        <div className="bg-surface-100 rounded-lg p-12 border border-primary-700/20 text-center">
          <p className="text-slate-400 text-lg">No networks found</p>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {networks.map((network) => (
            <div
              key={`${network.namespace}/${network.name}`}
              className="bg-surface-100 rounded-lg p-6 border border-primary-700/20"
            >
              <h3 className="text-lg font-semibold text-white mb-2">
                {network.name}
              </h3>
              <dl className="space-y-2">
                <div className="flex justify-between">
                  <dt className="text-slate-400 text-sm">Type</dt>
                  <dd className="text-white text-sm capitalize">
                    {network.network_type}
                  </dd>
                </div>
                <div className="flex justify-between">
                  <dt className="text-slate-400 text-sm">Namespace</dt>
                  <dd className="text-white text-sm">{network.namespace}</dd>
                </div>
                {network.cidr && (
                  <div className="flex justify-between">
                    <dt className="text-slate-400 text-sm">CIDR</dt>
                    <dd className="text-white text-sm">{network.cidr}</dd>
                  </div>
                )}
                {network.vlan_id && (
                  <div className="flex justify-between">
                    <dt className="text-slate-400 text-sm">VLAN ID</dt>
                    <dd className="text-white text-sm">{network.vlan_id}</dd>
                  </div>
                )}
              </dl>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
