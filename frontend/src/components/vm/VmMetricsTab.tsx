import { AlertTriangle } from "lucide-react";
import MetricsChart from "@/components/MetricsChart";

interface VmMetricsTabProps {
  data: Array<{ timestamp: string; cpu: number; memory: number }>;
  isEstimated?: boolean;
}

export default function VmMetricsTab({ data, isEstimated }: VmMetricsTabProps) {
  return (
    <div className="space-y-6">
      {isEstimated && (
        <div className="flex items-center gap-2 px-4 py-2 bg-yellow-500/10 border border-yellow-500/30 rounded-lg text-yellow-400 text-sm">
          <AlertTriangle className="h-4 w-4 flex-shrink-0" />
          Prometheus is unreachable. Showing estimated values.
        </div>
      )}
      {data.length > 0 ? (
        <MetricsChart data={data} title="Resource Usage" />
      ) : (
        <div className="bg-slate-800 rounded-lg p-6 border border-slate-700 text-center">
          <p className="text-slate-400">Loading metrics...</p>
        </div>
      )}
    </div>
  );
}
