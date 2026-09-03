// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useEffect, useState } from "react";
import { BarChart3 } from "lucide-react";
import { getMonitoringDashboards } from "@/services/api";
import type { DashboardCatalogEntry } from "@/types";
import GrafanaPanel from "@/components/GrafanaPanel";

interface Props {
  /** Omit to self-fetch (e.g. standalone use on Intelligence.tsx); pass when the
   * parent already has this from a bundle load (e.g. ConfidentialHub.tsx). */
  dashboards?: DashboardCatalogEntry[];
  grafanaUrl?: string | null;
  embedGrafana?: boolean;
}

export default function MonitoringDashboardsCard({
  dashboards: dashboardsProp,
  grafanaUrl: grafanaUrlProp,
  embedGrafana = true,
}: Props) {
  const selfFetch = dashboardsProp === undefined;
  const [fetched, setFetched] = useState<{
    dashboards: DashboardCatalogEntry[];
    grafanaUrl: string | null;
  }>({ dashboards: [], grafanaUrl: null });
  const [selected, setSelected] = useState<string>("confidential-fabric");

  useEffect(() => {
    if (!selfFetch) return;
    getMonitoringDashboards()
      .then((r) => setFetched({ dashboards: r.dashboards ?? [], grafanaUrl: r.grafanaUrl ?? null }))
      .catch(() => setFetched({ dashboards: [], grafanaUrl: null }));
  }, [selfFetch]);

  const dashboards = dashboardsProp ?? fetched.dashboards;
  const grafanaUrl = grafanaUrlProp ?? fetched.grafanaUrl;

  const active = dashboards.find((d) => d.id === selected) ?? dashboards[0];
  const embedUrl =
    grafanaUrl && active?.grafanaPath
      ? `${grafanaUrl.replace(/\/$/, "")}${active.grafanaPath}`
      : null;

  return (
    <div className="card-surface p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <BarChart3 className="h-5 w-5 text-[var(--ed-cyan)]" />
        Monitoring dashboards
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Built-in Prometheus query catalog — embed Grafana when configured
      </p>
      {dashboards.length === 0 ? (
        <p className="text-sm text-slate-500">No dashboards in catalog.</p>
      ) : (
        <>
          <div className="flex flex-wrap gap-2 mb-3">
            {dashboards.map((d) => (
              <button
                key={d.id}
                type="button"
                onClick={() => setSelected(d.id)}
                className={`text-xs px-2 py-1 rounded border ${
                  selected === d.id ? "" : "border-primary-700/25 text-slate-400 hover:text-white"
                }`}
                style={
                  selected === d.id
                    ? {
                        borderColor: "color-mix(in srgb, var(--ed-cyan) 40%, transparent)",
                        color: "var(--ed-cyan)",
                        background: "color-mix(in srgb, var(--ed-cyan) 10%, transparent)",
                      }
                    : undefined
                }
              >
                {d.title}
              </button>
            ))}
          </div>
          {active && (
            <div className="mb-3">
              <p className="text-xs text-slate-400 mb-2">{active.description}</p>
              <ul className="text-[11px] font-mono text-slate-500 space-y-1">
                {active.prometheusQueries.map((q) => (
                  <li key={q} className="truncate" title={q}>
                    {q}
                  </li>
                ))}
              </ul>
            </div>
          )}
          {embedGrafana && embedUrl && (
            <GrafanaPanel url={embedUrl} title={active?.title ?? "Grafana"} height={360} />
          )}
          {embedGrafana && !embedUrl && (
            <p className="text-xs text-slate-500">
              Set <code className="text-primary-300">RAGNAROK_GRAFANA_URL</code> to embed dashboards.
            </p>
          )}
        </>
      )}
    </div>
  );
}
