// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { Network } from "@/types";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";

interface VmNetworkTabProps {
  networks: Network[];
}

export default function VmNetworkTab({ networks }: VmNetworkTabProps) {
  return (
    <div className={`${CARD_SURFACE_CLASS} p-6`}>
      <div className="overview-section-header mb-4">
        <p className="section-label">Networking</p>
        <h3 className="section-title !mt-0">Networks</h3>
      </div>
      {networks.length === 0 ? (
        <p className="text-slate-400">No networks available</p>
      ) : (
        <div className="space-y-3">
          {networks.map((net) => (
            <div
              key={`${net.namespace}/${net.name}`}
              className="flex items-center justify-between p-3 card-surface"
            >
              <div>
                <p className="text-white font-medium">{net.name}</p>
                <p className="text-slate-400 text-sm">
                  {net.network_type} {net.cidr && `- ${net.cidr}`}
                </p>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
