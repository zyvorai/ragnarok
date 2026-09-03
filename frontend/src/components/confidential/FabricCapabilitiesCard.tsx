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
    <div
      className="rounded-lg p-4"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-violet) 20%, transparent)",
        background: "color-mix(in srgb, var(--ed-violet) 6%, transparent)",
      }}
    >
      <h3 className="text-sm font-semibold text-[var(--ed-violet)] flex items-center gap-2 mb-3">
        <Sparkles className="h-4 w-4" />
        Fabric capabilities
      </h3>
      <ul className="space-y-2">
        {list.map((f) => (
          <li key={f.feature} className="text-xs">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[var(--ed-ink-secondary)] font-mono">{f.feature}</span>
              <span
                className="px-1.5 py-0.5 rounded"
                style={
                  f.status === "available"
                    ? { color: "var(--ed-success)", background: "color-mix(in srgb, var(--ed-success) 18%, transparent)" }
                    : f.status === "preview"
                      ? { color: "var(--ed-warning)", background: "color-mix(in srgb, var(--ed-warning) 18%, transparent)" }
                      : { color: "var(--ed-ink-tertiary)", background: "color-mix(in srgb, var(--ed-ink-tertiary) 12%, transparent)" }
                }
              >
                {f.status}
              </span>
            </div>
            <p className="text-[var(--ed-ink-tertiary)] mt-0.5">{f.message}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
