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
      <h2 className="text-xl font-bold text-gray-900 mb-4">
        AI Resource Optimization
      </h2>
      <p className="text-gray-600 mb-6">
        ML-based recommendations for optimal resource allocation.
      </p>

      {recommendations.length === 0 ? (
        <div className="text-center py-12">
          <CheckCircle className="h-16 w-16 text-green-600 mx-auto mb-4" />
          <p className="text-lg font-medium text-gray-900 mb-2">
            Resources Optimized
          </p>
          <p className="text-gray-600">All VMs are efficiently allocated</p>
        </div>
      ) : (
        <div className="space-y-4">
          {recommendations.map((rec, idx) => (
            <div
              key={idx}
              className="border border-blue-200 rounded-lg p-6 bg-blue-50"
            >
              <div className="flex items-start justify-between mb-4">
                <div>
                  <h3 className="font-bold text-lg">{rec.vm_name}</h3>
                  <p className="text-sm text-gray-600">
                    Resource optimization opportunity
                  </p>
                </div>
                <span className="px-3 py-1 bg-blue-600 text-white rounded-full text-sm font-medium">
                  {rec.confidence.toFixed(0)}% confidence
                </span>
              </div>

              <div className="grid grid-cols-2 gap-4 mb-4">
                <div>
                  <p className="text-sm font-medium text-gray-700 mb-2">
                    Current Allocation
                  </p>
                  <div className="bg-white rounded p-3">
                    <p>CPU: {rec.current_cpu} cores</p>
                    <p>Memory: {rec.current_memory}</p>
                  </div>
                </div>
                <div>
                  <p className="text-sm font-medium text-gray-700 mb-2">
                    Recommended Allocation
                  </p>
                  <div className="bg-white rounded p-3">
                    <p className="text-green-600 font-medium">
                      CPU: {rec.recommended_cpu} cores
                    </p>
                    <p className="text-green-600 font-medium">
                      Memory: {rec.recommended_memory}
                    </p>
                  </div>
                </div>
              </div>

              <div className="bg-white rounded p-3 mb-4">
                <p className="text-sm font-medium text-gray-700 mb-1">
                  AI Reasoning:
                </p>
                <p className="text-gray-900">{rec.reasoning}</p>
              </div>

              <div className="flex items-center justify-between">
                <p className="text-sm text-gray-700">
                  Potential savings:{" "}
                  <span className="font-bold text-green-600">
                    ${rec.potential_savings.toFixed(2)}/month
                  </span>
                </p>
                <button
                  onClick={() => onApply(rec)}
                  className="px-4 py-2 bg-purple-600 text-white rounded hover:bg-purple-700 text-sm"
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
