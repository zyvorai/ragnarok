// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import {
  Brain,
  DollarSign,
  Activity,
  TrendingUp,
  Shield,
  Sparkles,
  AlertTriangle,
  MessageSquare,
  Zap,
} from "lucide-react";
import api, { getAuthConfig } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import { usePolling } from "@/hooks/usePolling";
import { useVmStore } from "@/stores/vm";
import ErrorAlert from "@/components/ui/ErrorAlert";
import type { CostReport, Anomaly, Recommendation, NlpResponse } from "@/types";
import AiOverviewTab from "@/components/ai/AiOverviewTab";
import NlpTab from "@/components/ai/NlpTab";
import CostTab from "@/components/ai/CostTab";
import AnomaliesTab from "@/components/ai/AnomaliesTab";
import RecommendationsTab from "@/components/ai/RecommendationsTab";
import HealingTab from "@/components/ai/HealingTab";

const tabs = [
  { id: "overview", name: "Overview", icon: Activity },
  { id: "nlp", name: "Natural Language", icon: MessageSquare },
  { id: "cost", name: "Cost Optimizer", icon: DollarSign },
  { id: "anomalies", name: "Anomaly Detector", icon: AlertTriangle },
  { id: "recommendations", name: "Resource Optimizer", icon: Zap },
  { id: "healing", name: "Auto-Healer", icon: Shield },
];

export default function AiDashboard({ embedded }: { embedded?: boolean } = {}) {
  const { canRunAi } = usePermissions();
  const [activeTab, setActiveTab] = useState("overview");
  const [costReport, setCostReport] = useState<CostReport | null>(null);
  const [anomalies, setAnomalies] = useState<Anomaly[]>([]);
  const [recommendations, setRecommendations] = useState<Recommendation[]>([]);
  const [nlpPrompt, setNlpPrompt] = useState("");
  const [nlpResponse, setNlpResponse] = useState<NlpResponse | null>(null);
  const [insightsLoading, setInsightsLoading] = useState(true);
  const [nlpLoading, setNlpLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [openaiConfigured, setOpenaiConfigured] = useState<boolean | null>(null);
  const { fetchVms } = useVmStore();

  useEffect(() => {
    getAuthConfig()
      .then((c) => setOpenaiConfigured(!!c.openai_configured))
      .catch(() => setOpenaiConfigured(false));
  }, []);

  const loadAiInsights = useCallback(async (isBackground = false) => {
    if (!isBackground) setInsightsLoading(true);
    try {
      // Fetch cost report, recommendations, and VM list in parallel
      const [costRes, recRes, vmList] = await Promise.allSettled([
        api.get("/ai/cost/cluster-report"),
        api.get("/ai/recommendations/cluster"),
        fetchVms(),
      ]);

      if (costRes.status === "fulfilled") setCostReport(costRes.value.data);
      if (recRes.status === "fulfilled")
        setRecommendations(recRes.value.data.recommendations || []);

      // Fetch anomalies for VMs in a single batch request
      if (vmList.status === "fulfilled" && Array.isArray(vmList.value)) {
        const names = vmList.value.slice(0, 50).map((vm: { name: string }) => vm.name).join(",");
        if (names) {
          const res = await api.get("/ai/anomalies", { params: { vm_names: names } });
          setAnomalies(res.data.anomalies || []);
        }
      }
    } catch {
      setError("Failed to load AI insights. Is the backend running?");
    } finally {
      setInsightsLoading(false);
    }
  }, [fetchVms]);

  useEffect(() => {
    loadAiInsights();
  }, [loadAiInsights]);

  usePolling(() => loadAiInsights(true), 30000);

  const handleApplyRecommendation = async (rec: Recommendation) => {
    try {
      await api.post("/ai/recommendations/apply", {
        vm_name: rec.vm_name,
        new_cpu: rec.recommended_cpu,
        new_memory: rec.recommended_memory,
      });
      setSuccess(`Successfully applied recommendation for ${rec.vm_name}`);
      loadAiInsights();
    } catch {
      setError("Failed to apply recommendation");
    }
  };

  const handleAutoHeal = async (vmName: string) => {
    try {
      const response = await api.post(`/ai/heal/${vmName}`);
      setSuccess(
        `Auto-healing initiated for ${vmName}: ${response.data.actions_count} actions taken`,
      );
      loadAiInsights();
    } catch {
      setError("Failed to trigger auto-heal");
    }
  };

  return (
    <div>
      {/* Header */}
      {!embedded && (
        <div className="mb-8">
          <div className="flex items-center gap-3 mb-2">
            <Brain className="h-10 w-10 text-primary-400" />
            <h1 className="text-3xl font-bold text-white">
              AI Intelligence Center
            </h1>
          </div>
          <p className="text-slate-400">
            AI-powered VM management with natural language, predictive scaling,
            and auto-healing
          </p>
        </div>
      )}

      {success && (
        <div
          className="mb-6 p-4 bg-success/10 border border-success rounded-lg text-success"
          role="status"
        >
          {success}
          <button
            onClick={() => setSuccess(null)}
            className="ml-2 underline text-sm"
          >
            Dismiss
          </button>
        </div>
      )}

      {openaiConfigured === false && (
        <div className="mb-6 p-4 rounded-lg border border-amber-500/30 bg-amber-500/10 text-amber-200/90 text-sm">
          <strong>Heuristic mode.</strong> Set <code className="text-amber-100">OPENAI_API_KEY</code> on
          the API server for GPT-powered natural language provisioning.
        </div>
      )}

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      {/* Stats Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-6 mb-8">
        <StatCard
          label="Monthly Cost"
          value={`$${costReport?.total_monthly_cost.toFixed(2) || "0.00"}`}
          sub="Current infrastructure cost"
          icon={<DollarSign className="h-5 w-5 text-success" />}
        />
        <StatCard
          label="AI Savings"
          value={`$${costReport?.total_potential_savings.toFixed(2) || "0.00"}`}
          sub="Identified by cost optimizer"
          icon={<TrendingUp className="h-5 w-5 text-info" />}
          valueColor="text-success"
        />
        <StatCard
          label="Anomalies"
          value={String(anomalies.length)}
          sub="Detected issues"
          icon={<AlertTriangle className="h-5 w-5 text-warning" />}
        />
        <StatCard
          label="Recommendations"
          value={String(recommendations.length)}
          sub="Optimization opportunities"
          icon={<Sparkles className="h-5 w-5 text-primary-400" />}
        />
      </div>

      {/* Tabs */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 mb-6">
        <div className="border-b border-primary-700/20">
          <nav className="flex -mb-px" role="tablist">
            {tabs.map((tab) => (
              <button
                key={tab.id}
                id={`ai-tab-${tab.id}`}
                role="tab"
                aria-selected={activeTab === tab.id}
                aria-controls={`ai-panel-${tab.id}`}
                onClick={() => setActiveTab(tab.id)}
                className={`flex items-center gap-2 px-6 py-4 text-sm font-medium border-b-2 ${
                  activeTab === tab.id
                    ? "border-primary-400 text-primary-400"
                    : "border-transparent text-slate-400 hover:text-white hover:border-primary-700/20"
                }`}
              >
                <tab.icon className="h-4 w-4" />
                {tab.name}
              </button>
            ))}
          </nav>
        </div>
      </div>

      {/* Tab Content */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-6" role="tabpanel" id={`ai-panel-${activeTab}`} aria-labelledby={`ai-tab-${activeTab}`}>
        {insightsLoading && activeTab !== "nlp" ? (
          <p className="text-slate-400 text-center py-8">Loading AI insights...</p>
        ) : (
          <>
            {activeTab === "overview" && <AiOverviewTab />}
            {activeTab === "nlp" && (
              <NlpTab
                nlpPrompt={nlpPrompt}
                setNlpPrompt={setNlpPrompt}
                nlpResponse={nlpResponse}
                setNlpResponse={setNlpResponse}
                nlpLoading={nlpLoading}
                setNlpLoading={setNlpLoading}
                setError={setError}
                onSuccess={setSuccess}
              />
            )}
            {activeTab === "cost" && costReport ? (
              <CostTab costReport={costReport} />
            ) : activeTab === "cost" ? (
              <p className="text-slate-400 text-center py-8">
                Cost report unavailable. Check backend connectivity.
              </p>
            ) : null}
            {activeTab === "anomalies" && (
              <AnomaliesTab
                anomalies={anomalies}
                onAutoHeal={handleAutoHeal}
                canRunAi={canRunAi}
              />
            )}
            {activeTab === "recommendations" && (
              <RecommendationsTab
                recommendations={recommendations}
                onApply={handleApplyRecommendation}
              />
            )}
            {activeTab === "healing" && <HealingTab />}
          </>
        )}
      </div>
    </div>
  );
}

function StatCard({
  label,
  value,
  sub,
  icon,
  valueColor = "text-white",
}: {
  label: string;
  value: string;
  sub: string;
  icon: React.ReactNode;
  valueColor?: string;
}) {
  return (
    <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-6">
      <div className="flex items-center justify-between mb-2">
        <h3 className="text-sm font-medium text-slate-400">{label}</h3>
        {icon}
      </div>
      <p className={`text-2xl font-bold ${valueColor}`}>{value}</p>
      <p className="text-xs text-slate-500 mt-1">{sub}</p>
    </div>
  );
}
