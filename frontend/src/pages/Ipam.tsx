// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Network } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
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
    try {
      const [v, s] = await Promise.all([
        getVmiIps(ns.trim() || undefined),
        getServiceIps(ns.trim() || undefined),
      ]);
      setVmi(v);
      setSvc(s);
    } catch {
      setErr("Failed to load IP allocations");
    } finally {
      setLoading(false);
    }
  }, [ns]);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-white flex items-center gap-2">
          <Network className="h-7 w-7 text-primary-400" />
          IP Address Management
        </h1>
        <p className="text-slate-400 text-sm mt-1">
          KubeVirt VMI interface IPs and Kubernetes Service ClusterIPs.
        </p>
      </div>

      <div className="flex flex-wrap gap-2 items-center">
        <input
          placeholder="Filter namespace (optional)"
          value={ns}
          onChange={(e) => setNs(e.target.value)}
          className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm max-w-xs"
        />
        <button
          type="button"
          onClick={() => void load()}
          className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
        >
          Refresh
        </button>
      </div>

      {err && <ErrorAlert message={err} onDismiss={() => setErr(null)} />}
      {loading && <LoadingSpinner className="py-12" />}

      {!loading && (
        <>
          <section className="bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden">
            <h2 className="px-4 py-3 text-sm font-semibold text-white border-b border-primary-700/20">
              VM interface IPs ({vmi.length})
            </h2>
            {vmi.length === 0 ? (
              <EmptyState
                icon={Network}
                title="No VM IPs"
                description="No running VMIs with assigned IPs in this namespace."
              />
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full text-sm">
                  <thead className="text-slate-500 text-left">
                    <tr>
                      <th className="px-4 py-2">VM</th>
                      <th className="px-4 py-2">NS</th>
                      <th className="px-4 py-2">Interface</th>
                      <th className="px-4 py-2">IP</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-primary-700/10">
                    {vmi.map((r, i) => (
                      <tr key={`${r.namespace}/${r.vm_name}/${r.interface_name}-${i}`}>
                        <td className="px-4 py-2 text-white font-mono">{r.vm_name}</td>
                        <td className="px-4 py-2 text-slate-400">{r.namespace}</td>
                        <td className="px-4 py-2 text-slate-400">{r.interface_name}</td>
                        <td className="px-4 py-2 text-primary-300 font-mono">{r.ip_address}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          <section className="bg-surface-100 rounded-lg border border-primary-700/20 overflow-hidden">
            <h2 className="px-4 py-3 text-sm font-semibold text-white border-b border-primary-700/20">
              Service ClusterIPs ({svc.length})
            </h2>
            {svc.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No services found.</p>
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full text-sm">
                  <thead className="text-slate-500 text-left">
                    <tr>
                      <th className="px-4 py-2">Service</th>
                      <th className="px-4 py-2">NS</th>
                      <th className="px-4 py-2">Type</th>
                      <th className="px-4 py-2">Cluster IP</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-primary-700/10">
                    {svc.map((r) => (
                      <tr key={`${r.namespace}/${r.name}`}>
                        <td className="px-4 py-2 text-white font-mono">{r.name}</td>
                        <td className="px-4 py-2 text-slate-400">{r.namespace}</td>
                        <td className="px-4 py-2 text-slate-400">{r.service_type}</td>
                        <td className="px-4 py-2 text-primary-300 font-mono">{r.cluster_ip}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </>
      )}
    </div>
  );
}
