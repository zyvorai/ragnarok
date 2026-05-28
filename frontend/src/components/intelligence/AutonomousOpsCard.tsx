// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, Bot, RefreshCw } from "lucide-react";
import {
  executeAutonomousRemediation,
  getAutonomousOpsExecutions,
  getAutonomousOpsSnapshot,
} from "@/services/api";

type PolicyMode = "off" | "suggest" | "auto_low_risk";

function policyBannerClass(policy: PolicyMode): string {
  if (policy === "auto_low_risk") {
    return "border-emerald-500/30 bg-emerald-900/20 text-emerald-200";
  }
  if (policy === "off") {
    return "border-slate-600/40 bg-slate-900/40 text-slate-400";
  }
  return "border-amber-500/30 bg-amber-900/20 text-amber-200";
}

export default function AutonomousOpsCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [executions, setExecutions] = useState<Record<string, unknown>[]>([]);
  const [vmId, setVmId] = useState("");
  const [action, setAction] = useState("restart");
  const [namespace, setNamespace] = useState("default");
  const [status, setStatus] = useState<string | null>(null);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [busy, setBusy] = useState(false);

  const policy = (String(snapshot?.autonomyPolicy ?? "suggest") as PolicyMode) || "suggest";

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
    setBusy(true);
    setStatus(null);
    setConfirmOpen(false);
    try {
      await executeAutonomousRemediation({ vmId, action, namespace });
      setStatus("Remediation executed (or logged as failed)");
      refresh();
    } catch (e) {
      setStatus(e instanceof Error ? e.message : "Execution failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="card-surface p-4 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white flex items-center gap-2">
            <Bot className="h-5 w-5 text-orange-400" />
            Autonomous ops (721–730)
          </h3>
          <p className="text-sm text-slate-500">
            Executable remediation when policy allows auto_low_risk actions
          </p>
        </div>
        <button
          type="button"
          onClick={refresh}
          className="px-3 py-1.5 text-sm rounded-lg input-field text-slate-200 hover:bg-slate-700/50 flex items-center gap-1"
        >
          <RefreshCw className="h-3.5 w-3.5" />
          Refresh
        </button>
      </div>

      <div className={`text-sm rounded-lg border px-3 py-2 ${policyBannerClass(policy)}`}>
        <span className="font-medium">RAGNAROK_AUTONOMY_POLICY:</span>{" "}
        <code className="text-xs">{policy}</code>
        {policy === "off" && " — executions disabled"}
        {policy === "suggest" && " — manual confirmation required"}
        {policy === "auto_low_risk" && " — low-risk actions may run automatically"}
      </div>

      {snapshot && (
        <div className="grid grid-cols-2 md:grid-cols-3 gap-3 text-sm">
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Executions</div>
            <div className="text-white font-medium">{String(snapshot.executions ?? 0)}</div>
          </div>
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Actions</div>
            <div className="text-white font-medium">restart, start, stop</div>
          </div>
          <div className="card-surface px-2 py-1.5">
            <div className="text-slate-500 text-xs">Audit table</div>
            <div className="text-white font-medium">autonomous_remediation_executions</div>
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
              className="input-field text-sm w-full"
            />
            <input
              value={namespace}
              onChange={(e) => setNamespace(e.target.value)}
              placeholder="Namespace"
              className="input-field text-sm w-full"
            />
            <select
              value={action}
              onChange={(e) => setAction(e.target.value)}
              className="input-field text-sm w-full"
            >
              <option value="restart">restart</option>
              <option value="start">start</option>
              <option value="stop">stop</option>
            </select>
            <button
              type="button"
              disabled={policy === "off" || !vmId.trim() || busy}
              onClick={() => setConfirmOpen(true)}
              className="px-3 py-2 text-sm rounded-lg bg-orange-700 text-white hover:bg-orange-600 disabled:opacity-50"
            >
              Execute
            </button>
            {status && <p className="text-xs text-slate-400">{status}</p>}
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-slate-300 mb-2">Recent executions</h4>
          <div className="space-y-2 max-h-48 overflow-y-auto text-xs">
            {executions.length === 0 && (
              <p className="text-slate-500">No executions logged yet.</p>
            )}
            {executions.map((e) => (
              <div key={String(e.id)} className="card-surface px-2 py-1.5">
                <div className="text-white">
                  {String(e.action)} · {String(e.vmId)} · {String(e.status)}
                </div>
                <div className="text-slate-500 mt-1">{String(e.createdAt ?? "")}</div>
              </div>
            ))}
          </div>
        </div>
      </div>

      {confirmOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
          <div className="card-surface max-w-md w-full p-4 space-y-3">
            <h4 className="text-white font-semibold flex items-center gap-2">
              <AlertTriangle className="h-4 w-4 text-amber-400" />
              Confirm remediation
            </h4>
            <p className="text-sm text-slate-400">
              Run <strong className="text-white">{action}</strong> on VM{" "}
              <code className="text-orange-200">{vmId}</code> in namespace{" "}
              <code className="text-orange-200">{namespace}</code>?
            </p>
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setConfirmOpen(false)}
                className="px-3 py-1.5 text-sm rounded input-field"
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => void execute()}
                disabled={busy}
                className="px-3 py-1.5 text-sm rounded bg-orange-700 text-white disabled:opacity-50"
              >
                {busy ? "Running…" : "Confirm execute"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
