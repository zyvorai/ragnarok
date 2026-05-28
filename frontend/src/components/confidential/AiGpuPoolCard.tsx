// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Cpu, Sparkles } from "lucide-react";
import { Link } from "react-router-dom";
import { getGpuQuotaUsage } from "@/services/api";
import type { RuntimePoolEntry } from "@/types";

interface Props {
  pools: RuntimePoolEntry[];
}

export default function AiGpuPoolCard({ pools }: Props) {
  const aiPool = pools.find((p) => p.spec.name === "pool-ai-gpu-snp");
  const [quota, setQuota] = useState<{
    gpuPoolWorkloads: number;
    maxGpuConfidentialPods?: number;
    atLimit?: boolean;
  } | null>(null);

  useEffect(() => {
    getGpuQuotaUsage()
      .then(setQuota)
      .catch(() => setQuota(null));
  }, []);

  if (!aiPool) return null;

  const ready = aiPool.status.phase === "Ready";
  const atLimit = quota?.atLimit ?? false;

  return (
    <div className="rounded-lg border border-violet-500/25 bg-violet-950/20 p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <Sparkles className="h-5 w-5 text-violet-400" />
        Confidential AI · GPU pool
      </h2>
      <p className="text-sm text-slate-400 mb-3">
        {aiPool.spec.displayName} — RuntimeClass{" "}
        <code className="text-violet-300">{aiPool.spec.runtimeClass}</code>
      </p>
      <div className="flex flex-wrap gap-3 text-sm mb-3">
        <span className={ready ? "text-emerald-400" : "text-amber-400"}>
          {ready ? "Ready" : aiPool.status.phase}
        </span>
        <span className="text-slate-500">
          {aiPool.status.readyNodes}/{aiPool.status.nodeCount} nodes
        </span>
        <span className="text-slate-500 flex items-center gap-1">
          <Cpu className="h-3.5 w-3.5" />
          SEV-SNP + GPU
        </span>
      </div>
      {quota && (
        <div className="text-sm mb-3">
          <span className={atLimit ? "text-amber-400" : "text-slate-400"}>
            GPU workloads: {quota.gpuPoolWorkloads}
            {quota.maxGpuConfidentialPods != null && ` / ${quota.maxGpuConfidentialPods} quota`}
            {atLimit && " · at limit"}
          </span>
        </div>
      )}
      <Link
        to="/vms/create?preset=confidential-ai-gpu"
        className="inline-flex text-sm text-violet-300 hover:text-violet-200"
      >
        Create GPU confidential workload →
      </Link>
    </div>
  );
}
