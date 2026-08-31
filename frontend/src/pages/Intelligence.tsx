// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { Link, useSearchParams } from "react-router-dom";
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
import EditorialPage from "@/components/editorial/EditorialPage";
import EditorialHero from "@/components/editorial/EditorialHero";
import SectionBand from "@/components/editorial/SectionBand";
import FeatureSlab from "@/components/editorial/FeatureSlab";
import ProductSubnav from "@/components/editorial/ProductSubnav";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import AiDashboard from "./AiDashboard";
import ZyraPanel from "@/components/zyra/ZyraPanel";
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
import { useZyraContext } from "@/contexts/ZyraContext";
import { useShellUi } from "@/contexts/ShellUiContext";

const TABS = [
  { id: "hub", name: "Operations Hub", icon: Brain },
  { id: "zyra", name: "Zyra", icon: Sparkles },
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
  const [searchParams] = useSearchParams();
  const [tab, setTab] = useState<TabId>("hub");
  const [forecast, setForecast] = useState<ClusterIntelligenceForecast | null>(null);
  const [federation, setFederation] = useState<FederationSummary | null>(null);
  const [openaiConfigured, setOpenaiConfigured] = useState<boolean | null>(null);
  const copilotQuestion = searchParams.get("q") ?? undefined;
  const { setPendingQuestion } = useZyraContext();
  const { openZyra } = useShellUi();

  useEffect(() => {
    if (copilotQuestion && tab === "zyra") {
      setPendingQuestion(copilotQuestion);
      openZyra();
    }
  }, [copilotQuestion, tab, setPendingQuestion, openZyra]);

  useEffect(() => {
    const tabParam = searchParams.get("tab");
    if (tabParam === "copilot") {
      setTab("zyra");
      return;
    }
    if (tabParam && TABS.some((t) => t.id === tabParam)) {
      setTab(tabParam as TabId);
    }
  }, [searchParams]);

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

  const activeTab = TABS.find((t) => t.id === tab) ?? TABS[0];
  const federationVmTotal =
    federation?.clusters.reduce((sum, c) => sum + c.total_vms, 0) ?? null;

  return (
    <EditorialPage>
      <ProductSubnav
        brand="Intelligence"
        brandTo="/intelligence"
        links={[
          { label: "Overview", href: "#overview" },
          { label: "Hub", href: "#workbench" },
          { label: "Zyra", href: "#workbench" },
          { label: "Forecast", href: "#workbench" },
        ]}
        cta={{ label: "Ask Zyra", onClick: () => openZyra() }}
      />
      <EditorialHero
        brand="Intelligence"
        title="Facts first. Narrative second."
        lede="Operational intelligence — correlated, learned, and heuristic signals with explainability."
        actions={[
          { label: "Ask Zyra", onClick: () => openZyra(), variant: "primary" },
          { label: "Operations hub", onClick: () => setTab("hub"), variant: "learn" },
        ]}
      />

      <SectionBand id="overview" title="How it thinks" variant="muted">
        <div className="ed-feature-grid">
          <FeatureSlab
            title="Explainable"
            description="Every recommendation carries provenance — correlated, learned, or heuristic."
            onClick={() => setTab("hub")}
          />
          <FeatureSlab
            title="Zyra"
            description="Context-aware assistant on top of the deterministic intelligence core."
            onClick={() => {
              openZyra();
              setTab("zyra");
            }}
          />
          <FeatureSlab
            title="Forecast"
            description="Cluster capacity and risk signals before they become incidents."
            onClick={() => setTab("forecast")}
          />
        </div>
      </SectionBand>

      <SectionBand align="left" variant="default" id="workbench">
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Zyra"
          value={
            openaiConfigured === true
              ? "LLM"
              : openaiConfigured === false
                ? "Heuristic"
                : "…"
          }
          hint={
            openaiConfigured
              ? "OPENAI_API_KEY configured"
              : "Set OPENAI_API_KEY for narrative synthesis"
          }
          icon={MessageSquare}
          tone={openaiConfigured ? "success" : "warning"}
        />
        <StatTile
          label="Modules"
          value={TABS.length}
          hint={`Active: ${activeTab.name}`}
          icon={Brain}
          tone="info"
        />
        <StatTile
          label="CPU runway"
          value={
            forecast?.cpu_exhaustion_hours != null
              ? `${forecast.cpu_exhaustion_hours.toFixed(0)}h`
              : "—"
          }
          hint="Until exhaustion (forecast tab)"
          icon={TrendingUp}
          tone={
            forecast?.cpu_exhaustion_hours != null && forecast.cpu_exhaustion_hours < 48
              ? "warning"
              : "default"
          }
        />
        <StatTile
          label="Federation"
          value={federation?.clusters.length ?? "—"}
          hint={
            federationVmTotal != null ? `${federationVmTotal} VMs across clusters` : "Open federation tab"
          }
          icon={Globe}
          tone={(federation?.clusters.length ?? 0) > 0 ? "info" : "default"}
        />
      </div>

      {openaiConfigured === false && (
        <p className="text-xs text-amber-200/90 bg-amber-500/10 border border-amber-500/20 rounded px-3 py-2">
          <strong>Heuristic mode.</strong> Zyra works without an LLM; configure providers in Settings → AI Providers.
        </p>
      )}
      <p className="text-xs text-violet-200/90 bg-violet-500/10 border border-violet-500/20 rounded px-3 py-2 flex flex-wrap items-center gap-2">
        <Lock className="h-3.5 w-3.5 shrink-0" />
        Trust-aware placement and migration risk include confidential TEE signals. Fleet attestation and composite mode:{" "}
        <Link to="/confidential" className="text-primary-400 hover:underline">
          Confidential hub
        </Link>
      </p>

      <div className="flex gap-2 overflow-x-auto pb-1">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => setTab(t.id)}
            className={`tab-chip inline-flex shrink-0 items-center gap-2 ${tab === t.id ? "tab-chip-active" : ""}`}
          >
            <t.icon className="h-4 w-4" />
            {t.name}
          </button>
        ))}
      </div>

      {tab === "hub" && (
        <SectionCard
          title="Operations Hub"
          description="Fleet intelligence dashboard and correlated operational signals."
          icon={<Brain className="h-4 w-4" />}
        >
          <AiDashboard embedded />
        </SectionCard>
      )}
      {tab === "zyra" && (
        <SectionCard
          title="Zyra"
          description="Infrastructure operating assistant — context-aware analysis with specialist agents."
          icon={<Sparkles className="h-4 w-4" />}
        >
          <div className="max-w-2xl min-h-[320px]">
            <ZyraPanel
              placeholder="Why is the cluster degraded? Which VM should I investigate?"
            />
          </div>
        </SectionCard>
      )}
      {tab === "forecast" && forecast && (
        <SectionCard
          title="Cluster Forecast"
          description="Predicted resource exhaustion and explainable recommendations."
          icon={<TrendingUp className="h-4 w-4" />}
        >
          <div className="space-y-4 max-w-2xl">
            <div className="grid grid-cols-2 gap-4">
              <StatTile
                label="CPU exhaustion"
                value={
                  forecast.cpu_exhaustion_hours != null
                    ? `${forecast.cpu_exhaustion_hours.toFixed(0)}h`
                    : "—"
                }
                icon={TrendingUp}
              />
              <StatTile
                label="Memory exhaustion"
                value={
                  forecast.memory_exhaustion_hours != null
                    ? `${forecast.memory_exhaustion_hours.toFixed(0)}h`
                    : "—"
                }
                icon={TrendingUp}
                tone="info"
              />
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
        </SectionCard>
      )}
      {tab === "capacity" && (
        <SectionCard title="Capacity" icon={<Store className="h-4 w-4" />}>
          <CapacityMarketplaceCard />
        </SectionCard>
      )}
      {tab === "marketplace" && (
        <SectionCard title="Marketplace" icon={<Cloud className="h-4 w-4" />}>
          <MarketplacePhase31Card />
        </SectionCard>
      )}
      {tab === "advanced" && (
        <SectionCard title="Advanced" icon={<Rocket className="h-4 w-4" />}>
          <AdvancedPhasesCard />
        </SectionCard>
      )}
      {tab === "fleet" && (
        <SectionCard title="Fleet" icon={<Layers className="h-4 w-4" />}>
          <FleetPhases91Card />
        </SectionCard>
      )}
      {tab === "horizon" && (
        <SectionCard title="Horizon" icon={<Compass className="h-4 w-4" />}>
          <HorizonPhases141Card />
        </SectionCard>
      )}
      {tab === "v3" && (
        <SectionCard title="Platform v3" icon={<Boxes className="h-4 w-4" />}>
          <PlatformV3Card />
        </SectionCard>
      )}
      {tab === "v4" && (
        <SectionCard title="Platform v4" icon={<Orbit className="h-4 w-4" />}>
          <PlatformV4Card />
        </SectionCard>
      )}
      {tab === "v5" && (
        <SectionCard title="Platform v5" icon={<Sparkles className="h-4 w-4" />}>
          <PlatformV5Card />
        </SectionCard>
      )}
      {tab === "v6" && (
        <SectionCard title="Platform v6" icon={<Orbit className="h-4 w-4" />}>
          <PlatformV6Card />
        </SectionCard>
      )}
      {tab === "v7" && (
        <SectionCard title="Platform v7" icon={<Rocket className="h-4 w-4" />}>
          <PlatformV7Card />
        </SectionCard>
      )}
      {tab === "v8" && (
        <SectionCard title="Platform v8" icon={<Sparkles className="h-4 w-4" />}>
          <div className="space-y-6">
            <EdgeAiV8Card />
            <PlatformV8Card />
          </div>
        </SectionCard>
      )}
      {tab === "tuning" && (
        <SectionCard title="Self-tuning" icon={<SlidersHorizontal className="h-4 w-4" />}>
          <SelfTuningCard />
        </SectionCard>
      )}
      {tab === "monitoring" && (
        <SectionCard title="Monitoring" icon={<BarChart3 className="h-4 w-4" />}>
          <MonitoringDashboardsCard />
        </SectionCard>
      )}
      {tab === "federation" && federation && (
        <SectionCard
          title="Federation"
          description="Multi-cluster posture and cross-fleet recommendations."
          icon={<Globe className="h-4 w-4" />}
        >
          <div className="space-y-4">
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {federation.clusters.map((c) => (
                <div key={c.cluster_id} className="hub-link-card">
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
        </SectionCard>
      )}
      {tab === "roadmap" && (
        <SectionCard title="Roadmap" icon={<Map className="h-4 w-4" />}>
          <div className="space-y-6">
            <EcosystemQuickCards />
            <PhaseRoadmapCard />
          </div>
        </SectionCard>
      )}
      </SectionBand>
    </EditorialPage>
  );
}
