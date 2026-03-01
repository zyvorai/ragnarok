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
    borderColor: "border-purple-500/30",
    bgColor: "bg-purple-500/10",
    iconColor: "text-purple-400",
    statColor: "text-purple-400",
  },
  {
    icon: Zap,
    title: "Resource Optimizer",
    description:
      "ML-based analysis of usage patterns with intelligent CPU/memory optimization recommendations.",
    stat: "90% accuracy | 35% better utilization",
    borderColor: "border-blue-500/30",
    bgColor: "bg-blue-500/10",
    iconColor: "text-blue-400",
    statColor: "text-blue-400",
  },
  {
    icon: AlertTriangle,
    title: "Anomaly Detector",
    description:
      "Proactive detection of CPU spikes, memory leaks, and performance issues before they cause problems.",
    stat: "88% accuracy | 2 hours early warning",
    borderColor: "border-yellow-500/30",
    bgColor: "bg-yellow-500/10",
    iconColor: "text-yellow-400",
    statColor: "text-yellow-400",
  },
  {
    icon: DollarSign,
    title: "Cost Optimizer",
    description:
      "AI-driven cost analysis, waste detection, and savings recommendations with ROI calculation.",
    stat: "40% average cost reduction",
    borderColor: "border-green-500/30",
    bgColor: "bg-green-500/10",
    iconColor: "text-green-400",
    statColor: "text-green-400",
  },
  {
    icon: Shield,
    title: "Auto-Healer",
    description:
      "Self-healing infrastructure that automatically fixes crashes, OOM errors, and resource issues.",
    stat: "91% success rate | <500ms response",
    borderColor: "border-red-500/30",
    bgColor: "bg-red-500/10",
    iconColor: "text-red-400",
    statColor: "text-red-400",
  },
  {
    icon: TrendingUp,
    title: "Predictive Scaler",
    description:
      "ML-powered forecasting that scales resources BEFORE traffic spikes occur using time series analysis.",
    stat: "87% accuracy | 24h ahead prediction",
    borderColor: "border-indigo-500/30",
    bgColor: "bg-indigo-500/10",
    iconColor: "text-indigo-400",
    statColor: "text-indigo-400",
  },
];

export default function AiOverviewTab() {
  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">
        AI Features Overview
      </h2>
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
