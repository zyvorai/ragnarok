// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Cpu, Sparkles } from "lucide-react";
import { Link } from "react-router-dom";
import type { GpuQuotaUsage, RuntimePoolEntry } from "@/types";

interface Props {
  pools: RuntimePoolEntry[];
  quota: GpuQuotaUsage | null;
}

export default function AiGpuPoolCard({ pools, quota }: Props) {
  const aiPool = pools.find((p) => p.spec.name === "pool-ai-gpu-snp");

  if (!aiPool) return null;

  const ready = aiPool.status.phase === "Ready";
  const atLimit = quota?.atLimit ?? false;

  return (
    <div
      className="rounded-lg p-4"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-violet) 25%, transparent)",
        background: "color-mix(in srgb, var(--ed-violet) 8%, transparent)",
      }}
    >
      <h2 className="text-lg font-semibold text-[var(--ed-ink)] flex items-center gap-2 mb-1">
        <Sparkles className="h-5 w-5 text-[var(--ed-violet)]" />
        Confidential AI · GPU pool
      </h2>
      <p className="text-sm text-[var(--ed-ink-secondary)] mb-3">
        {aiPool.spec.displayName} — RuntimeClass{" "}
        <code className="text-[var(--ed-violet)]">{aiPool.spec.runtimeClass}</code>
      </p>
      <div className="flex flex-wrap gap-3 text-sm mb-3">
        <span className={ready ? "text-[var(--ed-success)]" : "text-[var(--ed-warning)]"}>
          {ready ? "Ready" : aiPool.status.phase}
        </span>
        <span className="text-[var(--ed-ink-tertiary)]">
          {aiPool.status.readyNodes}/{aiPool.status.nodeCount} nodes
        </span>
        <span className="text-[var(--ed-ink-tertiary)] flex items-center gap-1">
          <Cpu className="h-3.5 w-3.5" />
          SEV-SNP + GPU
        </span>
      </div>
      {quota && (
        <div className="text-sm mb-3">
          <span className={atLimit ? "text-[var(--ed-warning)]" : "text-[var(--ed-ink-secondary)]"}>
            GPU workloads: {quota.gpuPoolWorkloads}
            {quota.maxGpuConfidentialPods != null && ` / ${quota.maxGpuConfidentialPods} quota`}
            {atLimit && " · at limit"}
          </span>
        </div>
      )}
      <Link
        to="/vms/create?preset=confidential-ai-gpu"
        className="inline-flex text-sm text-[var(--ed-violet)] hover:opacity-80"
      >
        Create GPU confidential workload →
      </Link>
    </div>
  );
}
