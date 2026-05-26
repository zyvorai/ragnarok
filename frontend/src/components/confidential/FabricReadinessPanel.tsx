// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle2, AlertTriangle, Circle } from "lucide-react";
import type { FabricReadiness } from "@/types";

interface Props {
  readiness: FabricReadiness | null;
}

function StatusIcon({ status }: { status: string }) {
  if (status === "ready") return <CheckCircle2 className="h-4 w-4 text-emerald-400" />;
  if (status === "degraded" || status === "no_capacity")
    return <AlertTriangle className="h-4 w-4 text-amber-400" />;
  return <Circle className="h-4 w-4 text-slate-500" />;
}

export default function FabricReadinessPanel({ readiness }: Props) {
  if (!readiness) return null;
  const items = [
    {
      label: "CoCo / Kata",
      status: readiness.coco.status,
      hint: readiness.coco.hint,
    },
    {
      label: "SPIRE",
      status: readiness.spire.status,
      hint: readiness.spire.agentReachable ? "Agent reachable" : "Agent not detected",
    },
    {
      label: "Aether composite",
      status: readiness.aether.compositeLinked ? "ready" : "optional",
      hint: readiness.aether.compositeLinked ? "Linked" : "Not linked",
    },
    {
      label: "Runtime pools",
      status: readiness.runtimePools.status,
      hint: `${readiness.runtimePools.ready}/${readiness.runtimePools.total} ready`,
    },
    ...(readiness.runtimeClasses
      ? [
          {
            label: "RuntimeClasses",
            status: readiness.runtimeClasses.status,
            hint: `${readiness.runtimeClasses.ready}/${readiness.runtimeClasses.probed.length} installed`,
          },
        ]
      : []),
  ];
  return (
    <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
      <h2 className="text-white text-sm font-semibold mb-3">Fabric readiness</h2>
      <ul className="space-y-2">
        {items.map((item) => (
          <li key={item.label} className="flex items-start gap-2 text-sm">
            <StatusIcon status={item.status} />
            <div>
              <span className="text-slate-200">{item.label}</span>
              <span className="text-slate-500 text-xs block">{item.hint}</span>
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}
