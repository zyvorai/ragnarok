// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Globe, Network, Server } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { INPUT_FIELD_CLASS, SURFACE_PANEL_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import ErrorAlert from "@/components/ui/ErrorAlert";
import EmptyState from "@/components/ui/EmptyState";
import { getServiceIps, getVmiIps } from "@/services/api";

export default function Ipam() {
  const [ns, setNs] = useState("");
  const [vmi, setVmi] = useState<
    Array<{ vm_name: string; namespace: string; interface_name: string; ip_address: string }>
  >([]);
  const [svc, setSvc] = useState<
    Array<{ name: string; namespace: string; cluster_ip: string; service_type: string }>
  >([]);
  const [loading, setLoading] = useState(true);
  const [err, setErr] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setErr(null);
    const [vResult, sResult] = await Promise.allSettled([
      getVmiIps(ns.trim() || undefined),
      getServiceIps(ns.trim() || undefined),
    ]);
    if (vResult.status === "fulfilled") setVmi(vResult.value);
    if (sResult.status === "fulfilled") setSvc(sResult.value);
    if (vResult.status === "rejected" && sResult.status === "rejected") {
      setErr("Failed to load IP allocations");
    } else if (vResult.status === "rejected") {
      setErr("Failed to load VM interface IPs");
    } else if (sResult.status === "rejected") {
      setErr("Failed to load Service ClusterIPs");
    }
    setLoading(false);
  }, [ns]);

  useEffect(() => {
    load();
  }, [load]);

  const vmiNamespaces = new Set(vmi.map((r) => r.namespace)).size;
  const svcNamespaces = new Set(svc.map((r) => r.namespace)).size;

  return (
    <EditorialPage>
      <PageHeader
        title="IP Address Management"
        subtitle="KubeVirt VMI interface IPs and Kubernetes Service ClusterIPs"
        icon={<Network className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="VM interface IPs"
          value={vmi.length}
          hint={ns.trim() ? `Filtered: ${ns}` : "All namespaces"}
          icon={Server}
          tone="info"
        />
        <StatTile
          label="Service ClusterIPs"
          value={svc.length}
          hint="Kubernetes services"
          icon={Network}
        />
        <StatTile
          label="VM namespaces"
          value={vmiNamespaces}
          hint="With assigned IPs"
          icon={Globe}
        />
        <StatTile
          label="Service namespaces"
          value={svcNamespaces}
          hint="With ClusterIPs"
          icon={Globe}
        />
      </div>

      <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-center gap-2`}>
        <input
          placeholder="Filter namespace (optional)"
          value={ns}
          onChange={(e) => setNs(e.target.value)}
          className={`${INPUT_FIELD_CLASS} max-w-xs text-sm`}
        />
        <button
          type="button"
          onClick={() => void load()}
          className="rounded-lg bg-primary-600 px-4 py-2 text-sm text-white hover:bg-primary-500"
        >
          Apply filter
        </button>
      </div>

      {err && <ErrorAlert message={err} onDismiss={() => setErr(null)} />}
      {loading && <LoadingSpinner className="py-12" />}

      {!loading && (
        <>
          <SectionCard
            title="VM interface IPs"
            description="Running VMIs with assigned interface addresses."
            icon={<Server className="h-4 w-4" />}
            badge={
              <span className="rounded-full bg-primary-500/20 px-2.5 py-0.5 text-[10px] font-semibold uppercase text-primary-300">
                {vmi.length}
              </span>
            }
          >
            {vmi.length === 0 ? (
              <EmptyState
                icon={Network}
                title="No VM IPs"
                description="No running VMIs with assigned IPs in this namespace."
              />
            ) : (
              <DataTableShell>
                <div className="overflow-x-auto">
                  <table className="w-full text-sm">
                    <thead className="text-left text-slate-500">
                      <tr>
                        <th className={TABLE_TH_CLASS}>VM</th>
                        <th className={TABLE_TH_CLASS}>NS</th>
                        <th className={TABLE_TH_CLASS}>Interface</th>
                        <th className={TABLE_TH_CLASS}>IP</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-primary-700/10">
                      {vmi.map((r, i) => (
                        <tr key={`${r.namespace}/${r.vm_name}/${r.interface_name}-${i}`} className="table-row-hover">
                          <td className="px-6 py-2 font-mono text-white">{r.vm_name}</td>
                          <td className="px-6 py-2 text-slate-400">{r.namespace}</td>
                          <td className="px-6 py-2 text-slate-400">{r.interface_name}</td>
                          <td className="px-6 py-2 font-mono text-primary-300">{r.ip_address}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </DataTableShell>
            )}
          </SectionCard>

          <SectionCard
            title="Service ClusterIPs"
            description="Kubernetes service virtual IPs in the cluster."
            icon={<Network className="h-4 w-4" />}
            badge={
              <span className="rounded-full bg-primary-500/20 px-2.5 py-0.5 text-[10px] font-semibold uppercase text-primary-300">
                {svc.length}
              </span>
            }
          >
            {svc.length === 0 ? (
              <p className="py-6 text-sm text-[var(--ed-ink-secondary)]">No services found.</p>
            ) : (
              <DataTableShell>
                <div className="overflow-x-auto">
                  <table className="w-full text-sm">
                    <thead className="text-left text-slate-500">
                      <tr>
                        <th className={TABLE_TH_CLASS}>Service</th>
                        <th className={TABLE_TH_CLASS}>NS</th>
                        <th className={TABLE_TH_CLASS}>Type</th>
                        <th className={TABLE_TH_CLASS}>Cluster IP</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-primary-700/10">
                      {svc.map((r) => (
                        <tr key={`${r.namespace}/${r.name}`} className="table-row-hover">
                          <td className="px-6 py-2 font-mono text-white">{r.name}</td>
                          <td className="px-6 py-2 text-slate-400">{r.namespace}</td>
                          <td className="px-6 py-2 text-slate-400">{r.service_type}</td>
                          <td className="px-6 py-2 font-mono text-primary-300">{r.cluster_ip}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </DataTableShell>
            )}
          </SectionCard>
        </>
      )}
    </EditorialPage>
  );
}
