// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import {
  Activity,
  Cpu,
  ExternalLink,
  Gauge,
  Layers,
  Network,
  Radar,
  Server,
} from "lucide-react";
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
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { SkeletonPage } from "@/components/ui/Skeleton";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";
import ErrorAlert from "@/components/ui/ErrorAlert";
import PrometheusHint from "@/components/observability/PrometheusHint";

function MeshBadge({ count, label }: { count: number; label: string }) {
  return (
    <span
      className={`rounded-full px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide ${
        count > 0 ? "bg-primary-500/20 text-primary-200" : "bg-slate-700/50 text-slate-500"
      }`}
    >
      {count} {label}
    </span>
  );
}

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
    // `load` is redefined every render; re-run only on `nsFilter` changes, not on every render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [nsFilter]);

  useEffect(() => {
    getAuthConfig()
      .then((c) => setGrafanaUrl(c.grafana_url))
      .catch(() => setGrafanaUrl(null));
  }, []);

  if (loading && !overview) {
    return (
      <EditorialPage>
        <SkeletonPage />
      </EditorialPage>
    );
  }

  const istioCount = overview?.service_mesh.istio.length ?? 0;
  const linkerdCount = overview?.service_mesh.linkerd.length ?? 0;
  const promConfigured = !!overview?.network.prometheus_url?.trim();
  const promConnected = !!overview?.network.prometheus_connected;
  const rxSeries = net?.pod_traffic_receive.samples.length ?? 0;
  const txSeries = net?.pod_traffic_transmit.samples.length ?? 0;

  return (
    <EditorialPage>
      <PageHeader
        title="Observability"
        subtitle="Service mesh detection, Prometheus queries, and pod network traffic"
        icon={<Radar className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
        actions={
          <input
            type="text"
            placeholder="Filter namespace"
            value={nsFilter}
            onChange={(e) => setNsFilter(e.target.value)}
            className={`${INPUT_FIELD_CLASS} max-w-xs text-sm`}
            aria-label="Filter namespace"
          />
        }
      />

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Prometheus"
          value={
            !promConfigured ? "Not configured" : promConnected ? "Connected" : "Unreachable"
          }
          hint={overview?.network.prometheus_url || "Set RAGNAROK_PROMETHEUS_URL on API"}
          icon={Gauge}
          tone={promConnected ? "success" : "warning"}
        />
        <StatTile
          label="Grafana"
          value={grafanaUrl ? "Embedded" : "Not linked"}
          hint={grafanaUrl ? "Dashboard embed active" : "Set RAGNAROK_GRAFANA_URL on API"}
          icon={Layers}
          tone={grafanaUrl ? "info" : "default"}
        />
        <StatTile
          label="Service mesh"
          value={istioCount + linkerdCount}
          hint={`${istioCount} Istio · ${linkerdCount} Linkerd`}
          icon={Network}
          tone={istioCount + linkerdCount > 0 ? "info" : "default"}
        />
        <StatTile
          label="Network series"
          value={rxSeries + txSeries}
          hint={`${rxSeries} RX · ${txSeries} TX samples`}
          icon={Activity}
          tone={rxSeries + txSeries > 0 ? "success" : "warning"}
        />
      </div>

      {clusterMetrics ? <ClusterMetricsCards metrics={clusterMetrics} /> : null}

      <VmMetricsSummary />

      {grafanaUrl ? (
        <GrafanaPanel url={grafanaUrl} title="Grafana dashboards" />
      ) : (
        <SectionCard
          title="Grafana dashboards"
          description="Embed Grafana for richer traffic and capacity views."
          icon={<Layers className="h-4 w-4" />}
        >
          <p className="text-sm text-slate-400">
            Set{" "}
            <code className="rounded bg-slate-800/80 px-1.5 py-0.5 text-primary-300">
              RAGNAROK_GRAFANA_URL
            </code>{" "}
            on the API server to embed Grafana here. Prometheus queries below still work without
            Grafana.
          </p>
        </SectionCard>
      )}

      {overview && (
        <div className="grid gap-4 md:grid-cols-2">
          <SectionCard
            title="Istio"
            description="Namespaces with Istio sidecar injection detected."
            icon={<Network className="h-4 w-4" />}
            badge={<MeshBadge count={istioCount} label="namespaces" />}
          >
            {istioCount === 0 ? (
              <p className="text-sm text-[var(--ed-ink-secondary)]">No Istio-injected namespaces detected</p>
            ) : (
              <ul className="max-h-48 space-y-2 overflow-y-auto">
                {overview.service_mesh.istio.map((h) => (
                  <li
                    key={h.namespace}
                    className="flex items-center justify-between gap-2 rounded-lg border border-primary-700/20 bg-slate-900/40 px-3 py-2 text-xs"
                  >
                    <span className="font-mono text-slate-200">{h.namespace}</span>
                    <span className="text-slate-500">{h.reason}</span>
                  </li>
                ))}
              </ul>
            )}
          </SectionCard>

          <SectionCard
            title="Linkerd"
            description="Namespaces participating in a Linkerd mesh."
            icon={<Network className="h-4 w-4" />}
            badge={<MeshBadge count={linkerdCount} label="namespaces" />}
          >
            {linkerdCount === 0 ? (
              <p className="text-sm text-[var(--ed-ink-secondary)]">No Linkerd namespaces detected</p>
            ) : (
              <ul className="max-h-48 space-y-2 overflow-y-auto">
                {overview.service_mesh.linkerd.map((h) => (
                  <li
                    key={h.namespace}
                    className="flex items-center justify-between gap-2 rounded-lg border border-primary-700/20 bg-slate-900/40 px-3 py-2 text-xs"
                  >
                    <span className="font-mono text-slate-200">{h.namespace}</span>
                    <span className="text-slate-500">{h.reason}</span>
                  </li>
                ))}
              </ul>
            )}
          </SectionCard>
        </div>
      )}

      {overview?.network && (
        <SectionCard
          title="Prometheus queries"
          description="Suggested PromQL for traffic dashboards. Use Grafana or Prometheus UI directly."
          icon={<Gauge className="h-4 w-4" />}
          actions={
            promConfigured ? (
              <a
                href={overview.network.prometheus_url}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 text-xs text-primary-300 hover:text-primary-200"
              >
                Open Prometheus
                <ExternalLink className="h-3 w-3" />
              </a>
            ) : undefined
          }
        >
          {!promConfigured ? (
            <PrometheusHint />
          ) : (
            <>
              <p className="mb-3 break-all text-xs text-slate-400">{overview.network.prometheus_url}</p>
              <ul className="space-y-2">
                {overview.network.suggested_queries.map((q) => (
                  <li
                    key={q}
                    className="rounded-lg border border-primary-700/20 bg-slate-900/50 px-3 py-2 font-mono text-xs text-slate-300"
                  >
                    {q}
                  </li>
                ))}
              </ul>
              <p className="mt-3 text-xs text-slate-500">{overview.network.notes}</p>
            </>
          )}
        </SectionCard>
      )}

      {error && (
        <PrometheusHint reason="Observability API failed — check API logs and Prometheus connectivity." />
      )}

      {net && (
        <SectionCard
          title="Pod network (top 25)"
          description={net.notes}
          icon={<Activity className="h-4 w-4" />}
        >
          <div className="grid gap-4 md:grid-cols-2">
            <div className="rounded-xl border border-primary-700/20 bg-slate-900/40 p-4">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-medium text-slate-300">Receive</p>
                <span className="text-xs text-slate-500">{rxSeries} series</span>
              </div>
              <p className="truncate font-mono text-xs text-slate-400">{net.pod_traffic_receive.query}</p>
              {rxSeries === 0 && (
                <p className="mt-2 text-xs text-amber-400/90">
                  No samples — metric may not be scraped (Cilium/Hubble exporter).
                </p>
              )}
            </div>
            <div className="rounded-xl border border-primary-700/20 bg-slate-900/40 p-4">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-medium text-slate-300">Transmit</p>
                <span className="text-xs text-slate-500">{txSeries} series</span>
              </div>
              <p className="truncate font-mono text-xs text-slate-400">{net.pod_traffic_transmit.query}</p>
              {txSeries === 0 && (
                <p className="mt-2 text-xs text-amber-400/90">
                  No samples — metric may not be scraped (Cilium/Hubble exporter).
                </p>
              )}
            </div>
          </div>
        </SectionCard>
      )}

      {clusterMetrics && (
        <div className="grid grid-cols-2 gap-3 text-xs text-slate-500 md:grid-cols-4">
          <span className="inline-flex items-center gap-1">
            <Server className="h-3 w-3" /> {clusterMetrics.total_vms} VMs tracked
          </span>
          <span className="inline-flex items-center gap-1">
            <Cpu className="h-3 w-3" /> {clusterMetrics.cpu_usage_percent.toFixed(1)}% CPU
          </span>
          <span className="inline-flex items-center gap-1">
            <Activity className="h-3 w-3" /> {clusterMetrics.memory_usage_percent.toFixed(1)}% memory
          </span>
          {clusterMetrics.is_estimated && (
            <span className="text-amber-400/90">Cluster metrics are estimated</span>
          )}
        </div>
      )}
    </EditorialPage>
  );
}
