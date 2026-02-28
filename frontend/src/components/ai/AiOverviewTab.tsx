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
    color: "purple",
  },
  {
    icon: Zap,
    title: "Resource Optimizer",
    description:
      "ML-based analysis of usage patterns with intelligent CPU/memory optimization recommendations.",
    stat: "90% accuracy | 35% better utilization",
    color: "blue",
  },
  {
    icon: AlertTriangle,
    title: "Anomaly Detector",
    description:
      "Proactive detection of CPU spikes, memory leaks, and performance issues before they cause problems.",
    stat: "88% accuracy | 2 hours early warning",
    color: "yellow",
  },
  {
    icon: DollarSign,
    title: "Cost Optimizer",
    description:
      "AI-driven cost analysis, waste detection, and savings recommendations with ROI calculation.",
    stat: "40% average cost reduction",
    color: "green",
  },
  {
    icon: Shield,
    title: "Auto-Healer",
    description:
      "Self-healing infrastructure that automatically fixes crashes, OOM errors, and resource issues.",
    stat: "91% success rate | <500ms response",
    color: "red",
  },
  {
    icon: TrendingUp,
    title: "Predictive Scaler",
    description:
      "ML-powered forecasting that scales resources BEFORE traffic spikes occur using time series analysis.",
    stat: "87% accuracy | 24h ahead prediction",
    color: "indigo",
  },
];

export default function AiOverviewTab() {
  return (
    <div>
      <h2 className="text-xl font-bold text-gray-900 mb-4">
        AI Features Overview
      </h2>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        {features.map((f) => {
          const Icon = f.icon;
          return (
            <div
              key={f.title}
              className={`border border-${f.color}-200 rounded-lg p-6 bg-${f.color}-50`}
            >
              <Icon className={`h-8 w-8 text-${f.color}-600 mb-3`} />
              <h3 className="font-bold text-lg mb-2">{f.title}</h3>
              <p className="text-gray-600 text-sm mb-3">{f.description}</p>
              <p className={`text-xs text-${f.color}-600 font-medium`}>
                {f.stat}
              </p>
            </div>
          );
        })}
      </div>
    </div>
  );
}
