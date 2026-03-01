import type { Volume } from "@/types";

interface VmStorageTabProps {
  volumes: Volume[];
}

export default function VmStorageTab({ volumes }: VmStorageTabProps) {
  return (
    <div className="bg-slate-800 rounded-lg p-6 border border-slate-700">
      <h3 className="text-lg font-semibold text-white mb-4">Storage Volumes</h3>
      {volumes.length === 0 ? (
        <p className="text-slate-400">No volumes available</p>
      ) : (
        <div className="space-y-3">
          {volumes.map((vol) => (
            <div
              key={`${vol.namespace}/${vol.name}`}
              className="flex items-center justify-between p-3 bg-slate-700/50 rounded"
            >
              <div>
                <p className="text-white font-medium">{vol.name}</p>
                <p className="text-slate-400 text-sm">
                  {vol.size} - {vol.storage_class}
                </p>
              </div>
              <span className="text-slate-400 text-sm">
                {vol.attached_to || "Unattached"}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
