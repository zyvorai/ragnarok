// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Brain, Loader2 } from "lucide-react";
import { postConfidentialPlacement } from "@/services/api";
import type { ConfidentialVmSpec, PlacementResult } from "@/types";

interface Props {
  vmName: string;
  confidential: ConfidentialVmSpec | undefined;
}

export default function ConfidentialPlacementCard({ vmName, confidential }: Props) {
  const [result, setResult] = useState<PlacementResult | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!confidential?.enabled || !vmName.trim()) {
      setResult(null);
      return;
    }
    let cancelled = false;
    setLoading(true);
    postConfidentialPlacement({
      vm_id: vmName,
      confidential,
    })
      .then((r) => {
        if (!cancelled) setResult(r);
      })
      .catch(() => {
        if (!cancelled) setResult(null);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmName, confidential]);

  if (!confidential?.enabled) return null;

  return (
    <div
      className="rounded-lg p-4 space-y-3"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-violet) 25%, transparent)",
        background: "color-mix(in srgb, var(--ed-violet) 6%, transparent)",
      }}
    >
      <h4 className="text-sm font-medium text-[var(--ed-violet)] flex items-center gap-2">
        <Brain className="h-4 w-4" />
        Confidential placement (advisory)
      </h4>
      {loading && (
        <p className="text-xs text-[var(--ed-ink-secondary)] flex items-center gap-2">
          <Loader2 className="h-3.5 w-3.5 animate-spin" />
          Scoring nodes for TEE labels and trust…
        </p>
      )}
      {!loading && result && (
        <>
          {result.candidates.length === 0 ? (
            <p className="text-xs text-[var(--ed-warning)]">
              No nodes meet confidential TEE requirements for {confidential.tee ?? "sev-snp"}.
            </p>
          ) : (
            <ul className="text-xs space-y-2 max-h-40 overflow-auto">
              {result.candidates.slice(0, 5).map((c) => (
                <li
                  key={c.node_name}
                  className="flex justify-between gap-2 card-surface p-2"
                >
                  <span className="text-[var(--ed-ink)] font-mono">{c.node_name}</span>
                  <span className="text-[var(--ed-success)] shrink-0">{c.score.toFixed(0)}</span>
                </li>
              ))}
            </ul>
          )}
          {result.recommendations[0] && (
            <p className="text-xs text-[var(--ed-ink-tertiary)]">{result.recommendations[0].why}</p>
          )}
        </>
      )}
      <p className="text-[11px] text-[var(--ed-ink-tertiary)]">Does not override Kubernetes scheduling.</p>
    </div>
  );
}
