// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { Volume } from "@/types";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

interface VmStorageTabProps {
  volumes: Volume[];
}

export default function VmStorageTab({ volumes }: VmStorageTabProps) {
  return (
    <div className={`${CARD_SURFACE_CLASS} p-6`}>
      <div className="overview-section-header mb-4">
        <p className="section-label">Storage</p>
        <h3 className="section-title !mt-0">Storage Volumes</h3>
      </div>
      {volumes.length === 0 ? (
        <p className="text-slate-400">No volumes available</p>
      ) : (
        <div className="space-y-3">
          {volumes.map((vol) => (
            <div
              key={`${vol.namespace}/${vol.name}`}
              className="flex items-center justify-between p-3 card-surface"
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
