import { CheckCircle } from "lucide-react";
import type { Anomaly } from "@/types";

interface AnomaliesTabProps {
  anomalies: Anomaly[];
  onAutoHeal: (vmName: string) => void;
}

export default function AnomaliesTab({
  anomalies,
  onAutoHeal,
}: AnomaliesTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-gray-900 mb-4">
        AI Anomaly Detection
      </h2>
      <p className="text-gray-600 mb-6">
        Proactive detection of issues before they cause problems.
      </p>

      {anomalies.length === 0 ? (
        <div className="text-center py-12">
          <CheckCircle className="h-16 w-16 text-green-600 mx-auto mb-4" />
          <p className="text-lg font-medium text-gray-900 mb-2">
            All Systems Healthy
          </p>
          <p className="text-gray-600">
            No anomalies detected in your infrastructure
          </p>
        </div>
      ) : (
        <div className="space-y-4">
          {anomalies.map((anomaly, idx) => (
            <div
              key={idx}
              className={`border rounded-lg p-6 ${
                anomaly.severity === "critical"
                  ? "border-red-300 bg-red-50"
                  : anomaly.severity === "warning"
                    ? "border-yellow-300 bg-yellow-50"
                    : "border-blue-300 bg-blue-50"
              }`}
            >
              <div className="flex items-start justify-between mb-3">
                <div>
                  <h3 className="font-bold text-lg">{anomaly.vm_name}</h3>
                  <p className="text-sm text-gray-600">
                    {anomaly.anomaly_type.replace("_", " ")}
                  </p>
                </div>
                <div className="text-right">
                  <span
                    className={`px-3 py-1 rounded-full text-sm font-medium ${
                      anomaly.severity === "critical"
                        ? "bg-red-600 text-white"
                        : anomaly.severity === "warning"
                          ? "bg-yellow-600 text-white"
                          : "bg-blue-600 text-white"
                    }`}
                  >
                    {anomaly.severity}
                  </span>
                  <p className="text-xs text-gray-600 mt-1">
                    {anomaly.confidence.toFixed(0)}% confidence
                  </p>
                </div>
              </div>

              <p className="text-gray-700 mb-3">{anomaly.description}</p>

              <div className="bg-white rounded p-3">
                <p className="text-sm font-medium text-gray-700 mb-1">
                  Recommended Action:
                </p>
                <p className="text-gray-900">{anomaly.recommended_action}</p>
              </div>

              <div className="mt-4">
                <button
                  onClick={() => onAutoHeal(anomaly.vm_name)}
                  className="px-4 py-2 bg-purple-600 text-white rounded hover:bg-purple-700 text-sm"
                >
                  Auto-Heal Now
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
