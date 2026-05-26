// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { Volume } from "@/types";

interface VmStorageTabProps {
  volumes: Volume[];
}

export default function VmStorageTab({ volumes }: VmStorageTabProps) {
  return (
    <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
      <h3 className="text-lg font-semibold text-white mb-4">Storage Volumes</h3>
      {volumes.length === 0 ? (
        <p className="text-slate-400">No volumes available</p>
      ) : (
        <div className="space-y-3">
          {volumes.map((vol) => (
            <div
              key={`${vol.namespace}/${vol.name}`}
              className="flex items-center justify-between p-3 bg-surface-50 rounded"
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
