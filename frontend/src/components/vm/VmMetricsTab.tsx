// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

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
        <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20 text-center">
          <p className="text-slate-400">Loading metrics...</p>
        </div>
      )}
    </div>
  );
}
