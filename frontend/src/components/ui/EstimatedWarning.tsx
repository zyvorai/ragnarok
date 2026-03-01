import { AlertTriangle } from "lucide-react";

export default function EstimatedWarning() {
  return (
    <div className="flex items-center gap-2 mb-4 px-4 py-2 bg-yellow-500/10 border border-yellow-500/30 rounded-lg text-yellow-400 text-sm">
      <AlertTriangle className="h-4 w-4 flex-shrink-0" />
      Prometheus is unreachable. Showing estimated values.
    </div>
  );
}
