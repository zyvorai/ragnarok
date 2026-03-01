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
import api from "@/services/api";
import { getVms } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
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

export default function AiDashboard() {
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

  const loadAiInsights = useCallback(async (isBackground = false) => {
    if (!isBackground) setInsightsLoading(true);
    try {
      // Fetch cost report, recommendations, and VM list in parallel
      const [costRes, recRes, vmList] = await Promise.allSettled([
        api.get("/ai/cost/cluster-report"),
        api.get("/ai/recommendations/cluster"),
        getVms(),
      ]);

      if (costRes.status === "fulfilled") setCostReport(costRes.value.data);
      if (recRes.status === "fulfilled")
        setRecommendations(recRes.value.data.recommendations || []);

      // Fetch anomalies for VMs in parallel
      if (vmList.status === "fulfilled") {
        const vmSlice = vmList.value.vms.slice(0, 5);
        const anomalyResults = await Promise.allSettled(
          vmSlice.map((vm) => api.get(`/ai/anomalies/${vm.name}`)),
        );
        const allAnomalies: Anomaly[] = [];
        for (const result of anomalyResults) {
          if (result.status === "fulfilled") {
            allAnomalies.push(...(result.value.data.anomalies || []));
          }
        }
        setAnomalies(allAnomalies);
      }
    } catch {
      setError("Failed to load AI insights. Is the backend running?");
    } finally {
      setInsightsLoading(false);
    }
  }, []);

  useEffect(() => {
    loadAiInsights();
  }, [loadAiInsights]);

  usePolling(() => loadAiInsights(true), 30000);

  const handleNlpSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!nlpPrompt.trim()) return;

    setNlpLoading(true);
    try {
      const response = await api.post("/ai/nlp/parse", { prompt: nlpPrompt });
      setNlpResponse(response.data);
    } catch {
      setError("Failed to parse NLP request");
    } finally {
      setNlpLoading(false);
    }
  };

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
      <div className="mb-8">
        <div className="flex items-center gap-3 mb-2">
          <Brain className="h-10 w-10 text-purple-400" />
          <h1 className="text-3xl font-bold text-white">
            AI Intelligence Center
          </h1>
        </div>
        <p className="text-slate-400">
          AI-powered VM management with natural language, predictive scaling,
          and auto-healing
        </p>
      </div>

      {success && (
        <div
          className="mb-6 p-4 bg-green-500/10 border border-green-500 rounded-lg text-green-400"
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

      {error && (
        <div
          className="mb-6 p-4 bg-red-500/10 border border-red-500 rounded-lg text-red-400"
          role="alert"
        >
          {error}
          <button
            onClick={() => setError(null)}
            className="ml-2 underline text-sm"
          >
            Dismiss
          </button>
        </div>
      )}

      {/* Stats Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-6 mb-8">
        <StatCard
          label="Monthly Cost"
          value={`$${costReport?.total_monthly_cost.toFixed(2) || "0.00"}`}
          sub="Current infrastructure cost"
          icon={<DollarSign className="h-5 w-5 text-green-400" />}
        />
        <StatCard
          label="AI Savings"
          value={`$${costReport?.total_potential_savings.toFixed(2) || "0.00"}`}
          sub="Identified by cost optimizer"
          icon={<TrendingUp className="h-5 w-5 text-blue-400" />}
          valueColor="text-green-400"
        />
        <StatCard
          label="Anomalies"
          value={String(anomalies.length)}
          sub="Detected issues"
          icon={<AlertTriangle className="h-5 w-5 text-yellow-400" />}
        />
        <StatCard
          label="Recommendations"
          value={String(recommendations.length)}
          sub="Optimization opportunities"
          icon={<Sparkles className="h-5 w-5 text-purple-400" />}
        />
      </div>

      {/* Tabs */}
      <div className="bg-slate-800 rounded-lg border border-slate-700 mb-6">
        <div className="border-b border-slate-700">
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
                    ? "border-purple-400 text-purple-400"
                    : "border-transparent text-slate-400 hover:text-white hover:border-slate-600"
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
      <div className="bg-slate-800 rounded-lg border border-slate-700 p-6" role="tabpanel" id={`ai-panel-${activeTab}`} aria-labelledby={`ai-tab-${activeTab}`}>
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
                loading={nlpLoading}
                onSubmit={handleNlpSubmit}
                onSuccess={setSuccess}
                onError={setError}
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
              <AnomaliesTab anomalies={anomalies} onAutoHeal={handleAutoHeal} />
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
    <div className="bg-slate-800 rounded-lg border border-slate-700 p-6">
      <div className="flex items-center justify-between mb-2">
        <h3 className="text-sm font-medium text-slate-400">{label}</h3>
        {icon}
      </div>
      <p className={`text-2xl font-bold ${valueColor}`}>{value}</p>
      <p className="text-xs text-slate-500 mt-1">{sub}</p>
    </div>
  );
}
