import MetricsChart from "@/components/MetricsChart";

interface VmMetricsTabProps {
  data: Array<{ timestamp: string; cpu: number; memory: number }>;
}

export default function VmMetricsTab({ data }: VmMetricsTabProps) {
  return (
    <div className="space-y-6">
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
