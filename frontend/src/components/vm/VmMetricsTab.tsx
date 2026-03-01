import MetricsChart from "@/components/MetricsChart";
import EstimatedWarning from "@/components/ui/EstimatedWarning";

interface VmMetricsTabProps {
  data: Array<{ timestamp: string; cpu: number; memory: number }>;
  isEstimated?: boolean;
}

export default function VmMetricsTab({ data, isEstimated }: VmMetricsTabProps) {
  return (
    <div className="space-y-6">
      {isEstimated && <EstimatedWarning />}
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
