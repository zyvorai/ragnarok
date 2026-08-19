// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Sparkles } from "lucide-react";
import type { FeatureStatus } from "@/types";

const FABRIC_FEATURES = [
  "unified-preflight",
  "spiffe",
  "gpu-snp",
  "side-channel",
  "ai-trust-engine",
  "governance-enforcement",
  "audit-export",
  "operator-sync",
  "capacity-marketplace",
  "self-tuning",
] as const;

interface Props {
  features: Record<string, FeatureStatus>;
}

export default function FabricCapabilitiesCard({ features }: Props) {
  const list = FABRIC_FEATURES.map(
    (f) => features[f] ?? { feature: f, status: "unknown", message: "Could not load status" },
  );

  return (
    <div className="rounded-lg border border-violet-500/20 bg-violet-500/5 p-4">
      <h3 className="text-sm font-semibold text-violet-200 flex items-center gap-2 mb-3">
        <Sparkles className="h-4 w-4" />
        Fabric capabilities
      </h3>
      <ul className="space-y-2">
        {list.map((f) => (
          <li key={f.feature} className="text-xs">
            <div className="flex items-center justify-between gap-2">
              <span className="text-slate-300 font-mono">{f.feature}</span>
              <span
                className={`px-1.5 py-0.5 rounded ${
                  f.status === "available"
                    ? "bg-emerald-500/20 text-emerald-300"
                    : f.status === "preview"
                      ? "bg-amber-500/20 text-amber-300"
                      : "bg-slate-800/60 text-slate-500"
                }`}
              >
                {f.status}
              </span>
            </div>
            <p className="text-slate-500 mt-0.5">{f.message}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
