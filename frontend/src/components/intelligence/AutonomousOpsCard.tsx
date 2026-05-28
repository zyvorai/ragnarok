// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  executeAutonomousRemediation,
  getAutonomousOpsExecutions,
  getAutonomousOpsSnapshot,
} from "@/services/api";

export default function AutonomousOpsCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [executions, setExecutions] = useState<Record<string, unknown>[]>([]);
  const [vmId, setVmId] = useState("");
  const [action, setAction] = useState("restart");
  const [namespace, setNamespace] = useState("default");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getAutonomousOpsSnapshot().then(setSnapshot).catch(() => null),
      getAutonomousOpsExecutions().then(setExecutions).catch(() => setExecutions([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const execute = async () => {
    if (!vmId.trim()) return;
    setStatus(null);
    try {
      await executeAutonomousRemediation({ vmId, action, namespace });
      setStatus("Remediation executed (or logged as failed)");
      refresh();
    } catch (e) {
      setStatus(e instanceof Error ? e.message : "Execution failed");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">Autonomous ops (phases 721–730)</h3>
          <p className="text-sm text-slate-400">
            Executable remediation when RAGNAROK_AUTONOMY_POLICY=auto_low_risk
          </p>
        </div>
        <button
          type="button"
          onClick={refresh}
          className="px-3 py-1.5 text-sm rounded-lg bg-slate-800 text-slate-200 hover:bg-slate-700"
        >
          Refresh
        </button>
      </div>

      {snapshot && (
        <div className="grid grid-cols-2 md:grid-cols-3 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Policy</div>
            <div className="text-orange-300 font-medium">{String(snapshot.autonomyPolicy ?? "suggest")}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Executions</div>
            <div className="text-white font-medium">{String(snapshot.executions ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Actions</div>
            <div className="text-white font-medium">restart, start, stop</div>
          </div>
        </div>
      )}

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Execute remediation</h4>
          <div className="space-y-2">
            <input
              value={vmId}
              onChange={(e) => setVmId(e.target.value)}
              placeholder="VM name"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <input
              value={namespace}
              onChange={(e) => setNamespace(e.target.value)}
              placeholder="Namespace"
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            />
            <select
              value={action}
              onChange={(e) => setAction(e.target.value)}
              className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white"
            >
              <option value="restart">restart</option>
              <option value="start">start</option>
              <option value="stop">stop</option>
            </select>
            <button
              type="button"
              onClick={() => void execute()}
              className="px-3 py-2 text-sm rounded-lg bg-orange-700 text-white hover:bg-orange-600"
            >
              Execute
            </button>
            {status && <p className="text-xs text-slate-400">{status}</p>}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Recent executions</h4>
          <div className="space-y-2 max-h-48 overflow-y-auto text-xs">
            {executions.map((e) => (
              <div key={String(e.id)} className="rounded-lg bg-slate-950/80 p-3">
                <div className="text-white">
                  {String(e.action)} · {String(e.vmId)} · {String(e.status)}
                </div>
                <div className="text-slate-500 mt-1">{String(e.createdAt ?? "")}</div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
