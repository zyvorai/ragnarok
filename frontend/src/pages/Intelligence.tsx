// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { Link } from "react-router-dom";
import {
  Brain,
  MessageSquare,
  TrendingUp,
  AlertTriangle,
  Globe,
  Sparkles,
  Lock,
} from "lucide-react";
import { getAuthConfig, getClusterIntelligenceForecast, getFederationSummary } from "@/services/api";
import AiDashboard from "./AiDashboard";
import CopilotPanel from "@/components/intelligence/CopilotPanel";
import ExplainableCard from "@/components/intelligence/ExplainableCard";
import type { ClusterIntelligenceForecast, FederationSummary } from "@/types";

const TABS = [
  { id: "hub", name: "Operations Hub", icon: Brain },
  { id: "copilot", name: "Ops Copilot", icon: MessageSquare },
  { id: "forecast", name: "Cluster Forecast", icon: TrendingUp },
  { id: "federation", name: "Federation", icon: Globe },
] as const;

type TabId = (typeof TABS)[number]["id"];

export default function Intelligence() {
  const [tab, setTab] = useState<TabId>("hub");
  const [forecast, setForecast] = useState<ClusterIntelligenceForecast | null>(null);
  const [federation, setFederation] = useState<FederationSummary | null>(null);
  const [openaiConfigured, setOpenaiConfigured] = useState<boolean | null>(null);

  useEffect(() => {
    getAuthConfig()
      .then((c) => setOpenaiConfigured(!!c.openai_configured))
      .catch(() => setOpenaiConfigured(false));
  }, []);

  useEffect(() => {
    if (tab === "forecast") {
      getClusterIntelligenceForecast().then(setForecast).catch(() => setForecast(null));
    }
    if (tab === "federation") {
      getFederationSummary().then(setFederation).catch(() => setFederation(null));
    }
  }, [tab]);

  return (
    <div>
      <div className="mb-6">
        <h1 className="text-2xl font-bold text-white flex items-center gap-2">
          <Sparkles className="h-7 w-7 text-primary-400" />
          Intelligence
        </h1>
        <p className="text-slate-400 text-sm mt-1">
          Operational intelligence — correlated, learned, and heuristic signals with explainability.
        </p>
        {openaiConfigured === false && (
          <p className="mt-2 text-xs text-amber-200/90 bg-amber-500/10 border border-amber-500/20 rounded px-3 py-2">
            <strong>Heuristic mode.</strong> Copilot works without an LLM; set OPENAI_API_KEY for narrative synthesis.
          </p>
        )}
        <p className="mt-2 text-xs text-violet-200/90 bg-violet-500/10 border border-violet-500/20 rounded px-3 py-2 flex flex-wrap items-center gap-2">
          <Lock className="h-3.5 w-3.5 shrink-0" />
          Trust-aware placement and migration risk include confidential TEE signals. Fleet attestation and composite mode:{" "}
          <Link to="/confidential" className="text-primary-400 hover:underline">
            Confidential hub
          </Link>
        </p>
      </div>

      <div className="flex gap-2 mb-6 border-b border-primary-700/20 pb-2 overflow-x-auto">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => setTab(t.id)}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-sm whitespace-nowrap ${
              tab === t.id
                ? "bg-primary-600 text-white"
                : "text-slate-400 hover:bg-surface-100"
            }`}
          >
            <t.icon className="h-4 w-4" />
            {t.name}
          </button>
        ))}
      </div>

      {tab === "hub" && <AiDashboard embedded />}
      {tab === "copilot" && (
        <div className="max-w-2xl">
          <CopilotPanel placeholder="Why is the cluster degraded? Which VM should I investigate?" />
        </div>
      )}
      {tab === "forecast" && forecast && (
        <div className="space-y-4 max-w-2xl">
          <div className="grid grid-cols-2 gap-4 text-sm">
            <div className="rounded-lg bg-surface-100 p-4 border border-primary-700/20">
              <div className="text-slate-500">CPU exhaustion</div>
              <div className="text-xl text-white font-semibold">
                {forecast.cpu_exhaustion_hours != null
                  ? `${forecast.cpu_exhaustion_hours.toFixed(0)}h`
                  : "—"}
              </div>
            </div>
            <div className="rounded-lg bg-surface-100 p-4 border border-primary-700/20">
              <div className="text-slate-500">Memory exhaustion</div>
              <div className="text-xl text-white font-semibold">
                {forecast.memory_exhaustion_hours != null
                  ? `${forecast.memory_exhaustion_hours.toFixed(0)}h`
                  : "—"}
              </div>
            </div>
          </div>
          <ul className="text-sm text-slate-400 space-y-1">
            {forecast.drivers.map((d, i) => (
              <li key={i} className="flex items-start gap-2">
                <AlertTriangle className="h-4 w-4 text-warning shrink-0 mt-0.5" />
                {d}
              </li>
            ))}
          </ul>
          {forecast.recommendations.map((rec, i) => (
            <ExplainableCard key={i} rec={rec} />
          ))}
        </div>
      )}
      {tab === "federation" && federation && (
        <div className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {federation.clusters.map((c) => (
              <div
                key={c.cluster_id}
                className="rounded-lg bg-surface-100 border border-primary-700/20 p-4"
              >
                <div className="font-medium text-white">{c.cluster_name}</div>
                <div className="text-xs text-slate-500 mt-2 grid grid-cols-2 gap-2">
                  <span>VMs: {c.total_vms}</span>
                  <span>Incidents: {c.active_incidents}</span>
                  <span>CPU: {c.cpu_usage_percent.toFixed(0)}%</span>
                  <span>Mem: {c.memory_usage_percent.toFixed(0)}%</span>
                </div>
              </div>
            ))}
          </div>
          {federation.recommendations.map((rec, i) => (
            <ExplainableCard key={i} rec={rec} />
          ))}
        </div>
      )}
    </div>
  );
}
