// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { ShieldOff } from "lucide-react";
import { Link } from "react-router-dom";
import type { QuarantineRecord } from "@/types";

interface Props {
  records: QuarantineRecord[];
}

export default function QuarantineFleetCard({ records }: Props) {
  if (records.length === 0) {
    return (
      <div className="card-surface p-4">
        <h3 className="text-sm font-semibold text-white flex items-center gap-2 mb-1">
          <ShieldOff className="h-4 w-4 text-slate-400" />
          Trust quarantine
        </h3>
        <p className="text-xs text-slate-500">No enforced quarantines in fleet state.</p>
      </div>
    );
  }

  return (
    <div
      className="rounded-lg p-4"
      style={{
        border: "1px solid color-mix(in srgb, var(--ed-danger) 25%, transparent)",
        background: "color-mix(in srgb, var(--ed-danger) 6%, transparent)",
      }}
    >
      <h3 className="text-sm font-semibold text-[var(--ed-danger)] flex items-center gap-2 mb-3">
        <ShieldOff className="h-4 w-4" />
        Trust quarantine ({records.length})
      </h3>
      <ul className="text-xs space-y-2 max-h-40 overflow-auto">
        {records.map((r) => (
          <li
            key={r.vm_id}
            className="pb-2"
            style={{ borderBottom: "1px solid color-mix(in srgb, var(--ed-danger) 10%, transparent)" }}
          >
            <Link to={`/vms/${encodeURIComponent(r.vm_id)}`} className="text-[var(--ed-ink)] hover:underline">
              {r.vm_id}
            </Link>
            <span className="text-[var(--ed-danger)] ml-2">{r.action}</span>
            <p className="text-[var(--ed-ink-tertiary)] mt-0.5">{r.reason}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
