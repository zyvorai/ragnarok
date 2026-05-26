// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { ShieldOff } from "lucide-react";
import { Link } from "react-router-dom";
import api from "@/services/api";

interface QuarantineRecord {
  vm_id: string;
  action: string;
  reason: string;
  enforced_at: string;
}

export default function QuarantineFleetCard() {
  const [records, setRecords] = useState<QuarantineRecord[]>([]);

  useEffect(() => {
    api
      .get<{ success: boolean; data: QuarantineRecord[] }>(
        "/confidential/trust/quarantine",
      )
      .then((r) => setRecords(r.data.data ?? []))
      .catch(() => setRecords([]));
  }, []);

  if (records.length === 0) {
    return (
      <div className="rounded-lg border border-primary-700/25 bg-surface-100 p-4">
        <h3 className="text-sm font-semibold text-white flex items-center gap-2 mb-1">
          <ShieldOff className="h-4 w-4 text-slate-400" />
          Trust quarantine
        </h3>
        <p className="text-xs text-slate-500">No enforced quarantines in fleet state.</p>
      </div>
    );
  }

  return (
    <div className="rounded-lg border border-red-500/25 bg-red-500/5 p-4">
      <h3 className="text-sm font-semibold text-red-200 flex items-center gap-2 mb-3">
        <ShieldOff className="h-4 w-4" />
        Trust quarantine ({records.length})
      </h3>
      <ul className="text-xs space-y-2 max-h-40 overflow-auto">
        {records.map((r) => (
          <li key={r.vm_id} className="border-b border-red-500/10 pb-2">
            <Link to={`/vms/${encodeURIComponent(r.vm_id)}`} className="text-slate-200 hover:underline">
              {r.vm_id}
            </Link>
            <span className="text-red-300 ml-2">{r.action}</span>
            <p className="text-slate-500 mt-0.5">{r.reason}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
