// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useEffect, useState } from "react";
import { BarChart3 } from "lucide-react";
import { getMonitoringDashboards } from "@/services/api";
import type { DashboardCatalogEntry } from "@/types";
import GrafanaPanel from "@/components/GrafanaPanel";

export default function MonitoringDashboardsCard({ embedGrafana = true }: { embedGrafana?: boolean }) {
  const [dashboards, setDashboards] = useState<DashboardCatalogEntry[]>([]);
  const [grafanaUrl, setGrafanaUrl] = useState<string | null>(null);
  const [selected, setSelected] = useState<string>("confidential-fabric");

  useEffect(() => {
    getMonitoringDashboards()
      .then((r) => {
        setDashboards(r.dashboards ?? []);
        setGrafanaUrl(r.grafanaUrl ?? null);
      })
      .catch(() => {
        setDashboards([]);
        setGrafanaUrl(null);
      });
  }, []);

  const active = dashboards.find((d) => d.id === selected) ?? dashboards[0];
  const embedUrl =
    grafanaUrl && active?.grafanaPath
      ? `${grafanaUrl.replace(/\/$/, "")}${active.grafanaPath}`
      : null;

  return (
    <div className="card-surface p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <BarChart3 className="h-5 w-5 text-cyan-400" />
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
                  selected === d.id
                    ? "border-cyan-500/40 text-cyan-200 bg-cyan-500/10"
                    : "border-primary-700/25 text-slate-400 hover:text-white"
                }`}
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
