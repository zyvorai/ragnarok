// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Radar, Network, Activity } from "lucide-react";
import {
  getAuthConfig,
  getClusterMetrics,
  getObservabilityOverview,
  getNetworkObservabilityAggregates,
} from "@/services/api";
import GrafanaPanel from "@/components/GrafanaPanel";
import ClusterMetricsCards from "@/components/observability/ClusterMetricsCards";
import VmMetricsSummary from "@/components/observability/VmMetricsSummary";
import type { ClusterMetrics } from "@/types";
import type {
  NetworkObservabilityAggregates,
  ObservabilityOverview,
} from "@/types";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import PrometheusHint from "@/components/observability/PrometheusHint";

export default function Observability() {
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [overview, setOverview] = useState<ObservabilityOverview | null>(null);
  const [net, setNet] = useState<NetworkObservabilityAggregates | null>(null);
  const [grafanaUrl, setGrafanaUrl] = useState<string | null>(null);
  const [clusterMetrics, setClusterMetrics] = useState<ClusterMetrics | null>(null);
  const [nsFilter, setNsFilter] = useState("");

  const load = async () => {
    setLoading(true);
    setError(null);
    try {
      const [ov, agg, cm] = await Promise.all([
        getObservabilityOverview(),
        getNetworkObservabilityAggregates(nsFilter.trim() || undefined).catch(
          () => null,
        ),
        getClusterMetrics().catch(() => null),
      ]);
      setOverview(ov);
      setNet(agg);
      setClusterMetrics(cm);
    } catch {
      setError("Failed to load observability data");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, [nsFilter]);

  useEffect(() => {
    getAuthConfig()
      .then((c) => setGrafanaUrl(c.grafana_url))
      .catch(() => setGrafanaUrl(null));
  }, []);

  if (loading && !overview) {
    return <LoadingSpinner message="Loading observability…" />;
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-2xl font-bold text-white flex items-center gap-2">
            <Radar className="h-6 w-6 text-primary-400" />
            Observability
          </h2>
          <p className="text-sm text-slate-400 mt-1">
            Service mesh detection, Prometheus queries, and pod network traffic
          </p>
        </div>
        <input
          type="text"
          placeholder="Filter namespace"
          value={nsFilter}
          onChange={(e) => setNsFilter(e.target.value)}
          className="px-3 py-1.5 bg-surface-100 border border-primary-700/20 rounded-md text-sm text-white"
        />
      </div>

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      {clusterMetrics ? <ClusterMetricsCards metrics={clusterMetrics} /> : null}

      <VmMetricsSummary />

      {grafanaUrl ? (
        <GrafanaPanel url={grafanaUrl} title="Grafana dashboards" />
      ) : (
        <p className="text-xs text-slate-500 rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          Set <code className="text-primary-300">RAGNAROK_GRAFANA_URL</code> on the API server to embed Grafana
          here. Prometheus queries below still work without Grafana.
        </p>
      )}

      {overview && (
        <section className="grid md:grid-cols-2 gap-4">
          <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
            <h3 className="text-sm font-semibold text-white mb-3 flex items-center gap-2">
              <Network className="h-4 w-4" /> Istio ({overview.service_mesh.istio.length})
            </h3>
            {overview.service_mesh.istio.length === 0 ? (
              <p className="text-xs text-slate-500">No Istio-injected namespaces detected</p>
            ) : (
              <ul className="text-xs text-slate-300 space-y-1 max-h-40 overflow-y-auto">
                {overview.service_mesh.istio.map((h) => (
                  <li key={h.namespace}>
                    <span className="font-mono">{h.namespace}</span> — {h.reason}
                  </li>
                ))}
              </ul>
            )}
          </div>
          <div className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
            <h3 className="text-sm font-semibold text-white mb-3 flex items-center gap-2">
              <Network className="h-4 w-4" /> Linkerd ({overview.service_mesh.linkerd.length})
            </h3>
            {overview.service_mesh.linkerd.length === 0 ? (
              <p className="text-xs text-slate-500">No Linkerd namespaces detected</p>
            ) : (
              <ul className="text-xs text-slate-300 space-y-1 max-h-40 overflow-y-auto">
                {overview.service_mesh.linkerd.map((h) => (
                  <li key={h.namespace}>
                    <span className="font-mono">{h.namespace}</span> — {h.reason}
                  </li>
                ))}
              </ul>
            )}
          </div>
        </section>
      )}

      {error && (
        <PrometheusHint reason="Observability API failed — check API logs and Prometheus connectivity." />
      )}

      {overview?.network && (
        <section className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Prometheus</h3>
          {!overview.network.prometheus_url?.trim() ? (
            <PrometheusHint />
          ) : (
            <p className="text-xs text-slate-400 mb-2 break-all">{overview.network.prometheus_url}</p>
          )}
          <ul className="text-xs font-mono text-slate-300 space-y-1">
            {overview.network.suggested_queries.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
          <p className="text-xs text-slate-500 mt-2">{overview.network.notes}</p>
        </section>
      )}

      {net && (
        <section className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4">
          <h3 className="text-sm font-semibold text-white mb-3 flex items-center gap-2">
            <Activity className="h-4 w-4" /> Pod network (top 25)
          </h3>
          <p className="text-xs text-slate-500 mb-3">{net.notes}</p>
          <div className="grid md:grid-cols-2 gap-4 text-xs">
            <div>
              <p className="text-slate-400 mb-1">Receive</p>
              <p className="font-mono text-slate-300 truncate">{net.pod_traffic_receive.query}</p>
              <p className="text-slate-500 mt-1">{net.pod_traffic_receive.samples.length} series</p>
            </div>
            <div>
              <p className="text-slate-400 mb-1">Transmit</p>
              <p className="font-mono text-slate-300 truncate">{net.pod_traffic_transmit.query}</p>
              <p className="text-slate-500 mt-1">{net.pod_traffic_transmit.samples.length} series</p>
            </div>
          </div>
        </section>
      )}
    </div>
  );
}
