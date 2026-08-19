// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle } from "lucide-react";
import type { Recommendation } from "@/types";

interface RecommendationsTabProps {
  recommendations: Recommendation[];
  onApply: (rec: Recommendation) => void;
}

export default function RecommendationsTab({
  recommendations,
  onApply,
}: RecommendationsTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">
        AI Resource Optimization
      </h2>
      <p className="text-slate-400 mb-6">
        ML-based recommendations for optimal resource allocation.
      </p>

      {recommendations.length === 0 ? (
        <div className="text-center py-12">
          <CheckCircle className="h-16 w-16 text-success mx-auto mb-4" />
          <p className="text-lg font-medium text-white mb-2">
            Resources Optimized
          </p>
          <p className="text-slate-400">All VMs are efficiently allocated</p>
        </div>
      ) : (
        <div className="space-y-4">
          {recommendations.map((rec) => (
            <div
              key={`${rec.vm_name}-${rec.recommended_cpu}-${rec.recommended_memory}`}
              className="border border-info/50 rounded-lg p-6 bg-info/10"
            >
              <div className="flex items-start justify-between mb-4">
                <div>
                  <h3 className="font-bold text-lg text-white">{rec.vm_name}</h3>
                  <p className="text-sm text-slate-400">
                    Resource optimization opportunity
                  </p>
                </div>
                <span className="px-3 py-1 bg-info text-white rounded-full text-sm font-medium">
                  {rec.confidence.toFixed(0)}% confidence
                </span>
              </div>

              <div className="grid grid-cols-2 gap-4 mb-4">
                <div>
                  <p className="text-sm font-medium text-slate-300 mb-2">
                    Current Allocation
                  </p>
                  <div className="card-surface p-3">
                    <p className="text-slate-300">CPU: {rec.current_cpu} core{rec.current_cpu !== 1 ? "s" : ""}</p>
                    <p className="text-slate-300">Memory: {rec.current_memory}</p>
                  </div>
                </div>
                <div>
                  <p className="text-sm font-medium text-slate-300 mb-2">
                    Recommended Allocation
                  </p>
                  <div className="card-surface p-3">
                    <p className="text-success font-medium">
                      CPU: {rec.recommended_cpu} core{rec.recommended_cpu !== 1 ? "s" : ""}
                    </p>
                    <p className="text-success font-medium">
                      Memory: {rec.recommended_memory}
                    </p>
                  </div>
                </div>
              </div>

              <div className="card-surface p-3 mb-4">
                <p className="text-sm font-medium text-slate-300 mb-1">
                  AI Reasoning:
                </p>
                <p className="text-white">{rec.reasoning}</p>
              </div>

              <div className="flex items-center justify-between">
                <p className="text-sm text-slate-300">
                  Potential savings:{" "}
                  <span className="font-bold text-success">
                    ${rec.potential_savings.toFixed(2)}/month
                  </span>
                </p>
                <button
                  onClick={() => onApply(rec)}
                  className="px-4 py-2 bg-primary-500 text-white rounded hover:bg-primary-600 text-sm"
                >
                  Apply Recommendation
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
