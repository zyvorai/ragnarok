// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useZyraContext } from "@/contexts/ZyraContext";

export default function ZyraContextChips() {
  const { context } = useZyraContext();
  const chips: string[] = [];
  if (context.clusterId) chips.push(context.clusterId);
  if (context.namespace) chips.push(context.namespace);
  if (context.vmName) chips.push(context.vmName);
  if (context.incidentId) chips.push(`incident:${context.incidentId.slice(0, 8)}`);

  if (chips.length === 0) {
    return <span className="zyra-context-chip text-slate-500">Platform scope</span>;
  }

  return (
    <div className="flex flex-wrap gap-1">
      {chips.map((c) => (
        <span key={c} className="zyra-context-chip">
          {c}
        </span>
      ))}
    </div>
  );
}
