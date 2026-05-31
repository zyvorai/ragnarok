// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import {
  Brain,
  Zap,
  AlertTriangle,
  DollarSign,
  Shield,
  TrendingUp,
} from "lucide-react";

const features = [
  {
    icon: Brain,
    title: "Natural Language Provisioning",
    description:
      "Create VMs using plain English. Just describe what you want and AI converts it to specifications.",
    stat: "85-95% accuracy",
    borderColor: "border-primary-500/30",
    bgColor: "bg-primary-500/10",
    iconColor: "text-primary-400",
    statColor: "text-primary-400",
  },
  {
    icon: Zap,
    title: "Resource Optimizer",
    description:
      "ML-based analysis of usage patterns with intelligent CPU/memory optimization recommendations.",
    stat: "90% accuracy | 35% better utilization",
    borderColor: "border-info/30",
    bgColor: "bg-info/10",
    iconColor: "text-info",
    statColor: "text-info",
  },
  {
    icon: AlertTriangle,
    title: "Anomaly Detector",
    description:
      "Proactive detection of CPU spikes, memory leaks, and performance issues before they cause problems.",
    stat: "88% accuracy | 2 hours early warning",
    borderColor: "border-warning/30",
    bgColor: "bg-warning/10",
    iconColor: "text-warning",
    statColor: "text-warning",
  },
  {
    icon: DollarSign,
    title: "Cost Optimizer",
    description:
      "AI-driven cost analysis, waste detection, and savings recommendations with ROI calculation.",
    stat: "40% average cost reduction",
    borderColor: "border-success/30",
    bgColor: "bg-success/10",
    iconColor: "text-success",
    statColor: "text-success",
  },
  {
    icon: Shield,
    title: "Auto-Healer",
    description:
      "Self-healing infrastructure that automatically fixes crashes, OOM errors, and resource issues.",
    stat: "91% success rate | <500ms response",
    borderColor: "border-danger/30",
    bgColor: "bg-danger/10",
    iconColor: "text-danger",
    statColor: "text-danger",
  },
  {
    icon: TrendingUp,
    title: "Predictive Scaler",
    description:
      "ML-powered forecasting that scales resources BEFORE traffic spikes occur using time series analysis.",
    stat: "87% accuracy | 24h ahead prediction",
    borderColor: "border-primary-500/30",
    bgColor: "bg-primary-500/10",
    iconColor: "text-primary-400",
    statColor: "text-primary-400",
  },
];

export default function AiOverviewTab() {
  return (
    <div>
      <div className="overview-section-header mb-4">
        <p className="section-label">AI Platform</p>
        <h2 className="section-title !text-xl">AI Features Overview</h2>
      </div>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        {features.map((f) => {
          const Icon = f.icon;
          return (
            <div
              key={f.title}
              className={`border ${f.borderColor} rounded-lg p-6 ${f.bgColor}`}
            >
              <Icon className={`h-8 w-8 ${f.iconColor} mb-3`} />
              <h3 className="font-bold text-lg mb-2">{f.title}</h3>
              <p className="text-slate-400 text-sm mb-3">{f.description}</p>
              <p className={`text-xs ${f.statColor} font-medium`}>
                {f.stat}
              </p>
            </div>
          );
        })}
      </div>
    </div>
  );
}
