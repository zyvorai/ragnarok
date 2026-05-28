// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Sparkles } from "lucide-react";
import api from "@/services/api";

interface FeatureStatus {
  feature: string;
  status: string;
  message: string;
}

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

export default function FabricCapabilitiesCard() {
  const [features, setFeatures] = useState<FeatureStatus[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    Promise.all(
      FABRIC_FEATURES.map(async (f) => {
        try {
          const res = await api.get<FeatureStatus>(`/intelligence/features/${f}`);
          return res.data;
        } catch {
          return { feature: f, status: "unknown", message: "Could not load status" };
        }
      }),
    ).then((list) => {
      setFeatures(list);
      setLoading(false);
    });
  }, []);

  return (
    <div className="rounded-lg border border-violet-500/20 bg-violet-500/5 p-4">
      <h3 className="text-sm font-semibold text-violet-200 flex items-center gap-2 mb-3">
        <Sparkles className="h-4 w-4" />
        Fabric capabilities
      </h3>
      {loading ? (
        <p className="text-xs text-slate-500 animate-pulse">Loading feature status…</p>
      ) : (
        <ul className="space-y-2">
          {features.map((f) => (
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
      )}
    </div>
  );
}
