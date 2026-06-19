// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useZeusContext } from "@/contexts/ZeusContext";

export default function ZeusContextChips() {
  const { context } = useZeusContext();
  const chips: string[] = [];
  if (context.clusterId) chips.push(context.clusterId);
  if (context.namespace) chips.push(context.namespace);
  if (context.vmName) chips.push(context.vmName);
  if (context.incidentId) chips.push(`incident:${context.incidentId.slice(0, 8)}`);

  if (chips.length === 0) {
    return <span className="zeus-context-chip text-slate-500">Platform scope</span>;
  }

  return (
    <div className="flex flex-wrap gap-1">
      {chips.map((c) => (
        <span key={c} className="zeus-context-chip">
          {c}
        </span>
      ))}
    </div>
  );
}
