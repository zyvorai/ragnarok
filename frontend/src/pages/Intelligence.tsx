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
  Store,
  SlidersHorizontal,
  BarChart3,
  Map,
  Cloud,
  Rocket,
  Layers,
  Compass,
  Boxes,
  Orbit,
} from "lucide-react";
import { getAuthConfig, getClusterIntelligenceForecast, getFederationSummary } from "@/services/api";
import PageHeader from "@/components/PageHeader";
import AiDashboard from "./AiDashboard";
import CopilotPanel from "@/components/intelligence/CopilotPanel";
import ExplainableCard from "@/components/intelligence/ExplainableCard";
import CapacityMarketplaceCard from "@/components/intelligence/CapacityMarketplaceCard";
import SelfTuningCard from "@/components/intelligence/SelfTuningCard";
import PhaseRoadmapCard from "@/components/intelligence/PhaseRoadmapCard";
import EcosystemQuickCards from "@/components/intelligence/EcosystemQuickCards";
import MarketplacePhase31Card from "@/components/intelligence/MarketplacePhase31Card";
import AdvancedPhasesCard from "@/components/intelligence/AdvancedPhasesCard";
import FleetPhases91Card from "@/components/intelligence/FleetPhases91Card";
import HorizonPhases141Card from "@/components/intelligence/HorizonPhases141Card";
import PlatformV3Card from "@/components/intelligence/PlatformV3Card";
import PlatformV4Card from "@/components/intelligence/PlatformV4Card";
import PlatformV5Card from "@/components/intelligence/PlatformV5Card";
import PlatformV6Card from "@/components/intelligence/PlatformV6Card";
import PlatformV7Card from "@/components/intelligence/PlatformV7Card";
import PlatformV8Card from "@/components/intelligence/PlatformV8Card";
import EdgeAiV8Card from "@/components/intelligence/EdgeAiV8Card";
import MonitoringDashboardsCard from "@/components/confidential/MonitoringDashboardsCard";
import type { ClusterIntelligenceForecast, FederationSummary } from "@/types";

const TABS = [
  { id: "hub", name: "Operations Hub", icon: Brain },
  { id: "copilot", name: "Ops Copilot", icon: MessageSquare },
  { id: "forecast", name: "Cluster Forecast", icon: TrendingUp },
  { id: "capacity", name: "Capacity", icon: Store },
  { id: "marketplace", name: "Marketplace", icon: Cloud },
  { id: "advanced", name: "Advanced", icon: Rocket },
  { id: "fleet", name: "Fleet", icon: Layers },
  { id: "horizon", name: "Horizon", icon: Compass },
  { id: "v3", name: "Platform v3", icon: Boxes },
  { id: "v4", name: "Platform v4", icon: Orbit },
  { id: "v5", name: "Platform v5", icon: Sparkles },
  { id: "v6", name: "Platform v6", icon: Orbit },
  { id: "v7", name: "Platform v7", icon: Rocket },
  { id: "v8", name: "Platform v8", icon: Sparkles },
  { id: "tuning", name: "Self-tuning", icon: SlidersHorizontal },
  { id: "monitoring", name: "Monitoring", icon: BarChart3 },
  { id: "federation", name: "Federation", icon: Globe },
  { id: "roadmap", name: "Roadmap", icon: Map },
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
      <PageHeader
        title="Intelligence"
        subtitle="Operational intelligence — correlated, learned, and heuristic signals with explainability."
        icon={<Sparkles className="h-7 w-7 text-primary-400" />}
      />

      {openaiConfigured === false && (
        <p className="mb-2 text-xs text-amber-200/90 bg-amber-500/10 border border-amber-500/20 rounded px-3 py-2">
          <strong>Heuristic mode.</strong> Copilot works without an LLM; set OPENAI_API_KEY for narrative synthesis.
        </p>
      )}
      <p className="mb-6 text-xs text-violet-200/90 bg-violet-500/10 border border-violet-500/20 rounded px-3 py-2 flex flex-wrap items-center gap-2">
          <Lock className="h-3.5 w-3.5 shrink-0" />
          Trust-aware placement and migration risk include confidential TEE signals. Fleet attestation and composite mode:{" "}
          <Link to="/confidential" className="text-primary-400 hover:underline">
            Confidential hub
          </Link>
        </p>

      <div className="flex gap-2 mb-6 border-b border-slate-700/50 pb-2 overflow-x-auto">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => setTab(t.id)}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-sm whitespace-nowrap transition-colors ${
              tab === t.id
                ? "bg-blue-600/90 text-white shadow-lg shadow-blue-600/20"
                : "text-slate-400 hover:bg-slate-800/50 hover:text-slate-200"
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
            <div className="card-surface p-4">
              <div className="text-slate-500">CPU exhaustion</div>
              <div className="text-xl text-white font-semibold">
                {forecast.cpu_exhaustion_hours != null
                  ? `${forecast.cpu_exhaustion_hours.toFixed(0)}h`
                  : "—"}
              </div>
            </div>
            <div className="card-surface p-4">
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
      {tab === "capacity" && <CapacityMarketplaceCard />}
      {tab === "marketplace" && <MarketplacePhase31Card />}
      {tab === "advanced" && <AdvancedPhasesCard />}
      {tab === "fleet" && <FleetPhases91Card />}
      {tab === "horizon" && <HorizonPhases141Card />}
      {tab === "v3" && <PlatformV3Card />}
      {tab === "v4" && <PlatformV4Card />}
      {tab === "v5" && <PlatformV5Card />}
      {tab === "v6" && <PlatformV6Card />}
      {tab === "v7" && <PlatformV7Card />}
      {tab === "v8" && (
        <div className="space-y-6">
          <EdgeAiV8Card />
          <PlatformV8Card />
        </div>
      )}
      {tab === "tuning" && <SelfTuningCard />}
      {tab === "monitoring" && <MonitoringDashboardsCard />}
      {tab === "federation" && federation && (
        <div className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {federation.clusters.map((c) => (
              <div
                key={c.cluster_id}
                className="card-surface p-4"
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
      {tab === "roadmap" && (
        <div className="space-y-6">
          <EcosystemQuickCards />
          <PhaseRoadmapCard />
        </div>
      )}
    </div>
  );
}
