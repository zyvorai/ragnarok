// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useMemo } from "react";
import { Globe, Network as NetworkIcon } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { SkeletonPage } from "@/components/ui/Skeleton";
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

  // usePolling already fetches immediately on mount -- no separate effect needed.
  usePolling(fetchNetworks, 15000);

  const namespaces = useMemo(
    () => new Set(networks.map((n) => n.namespace)).size,
    [networks],
  );
  const withCidr = useMemo(() => networks.filter((n) => n.cidr).length, [networks]);

  if (loading) {
    return (
      <EditorialPage>
        <SkeletonPage />
      </EditorialPage>
    );
  }

  return (
    <EditorialPage>
      <PageHeader
        title="Networks"
        subtitle="Cluster network definitions and attachments"
        icon={<NetworkIcon className="h-7 w-7" />}
        onRefresh={fetchNetworks}
        refreshing={loading}
      />

      {error && (
        <div className="ed-wrap px-4 sm:px-6">
          <ErrorAlert message={error} />
        </div>
      )}

      <SectionCard
        title="At a glance"
        description="Networks available to attach to virtual machines."
        variant="default"
      >
        <div className="grid grid-cols-2 gap-4 lg:grid-cols-3">
          <StatTile label="Networks" value={networks.length} hint="Total definitions" icon={NetworkIcon} />
          <StatTile label="Namespaces" value={namespaces} hint="With network resources" icon={Globe} />
          <StatTile label="With CIDR" value={withCidr} hint="Networks with CIDR set" icon={NetworkIcon} tone="info" />
        </div>
      </SectionCard>

      <SectionCard
        title="Network inventory"
        description="KubeVirt / Multus network attachments available to VMs."
      >
        {networks.length === 0 ? (
          <div className="py-12 text-center">
            <NetworkIcon className="mx-auto mb-4 h-12 w-12 text-[var(--ed-ink-secondary)]" />
            <p className="text-[var(--ed-ink-secondary)]">No networks found</p>
          </div>
        ) : (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
            {networks.map((network) => (
              <article
                key={`${network.namespace}/${network.name}`}
                className="hub-link-card rounded-xl p-5 transition-all"
              >
                <h3 className="mb-3 text-lg font-semibold text-white">{network.name}</h3>
                <dl className="space-y-2">
                  <Row label="Type" value={network.network_type} />
                  <Row label="Namespace" value={network.namespace} />
                  {network.cidr && <Row label="CIDR" value={network.cidr} />}
                  {network.vlan_id && <Row label="VLAN ID" value={String(network.vlan_id)} />}
                </dl>
              </article>
            ))}
          </div>
        )}
      </SectionCard>
    </EditorialPage>
  );
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-2 text-sm">
      <dt className="text-slate-400">{label}</dt>
      <dd className="text-right capitalize text-white">{value}</dd>
    </div>
  );
}
