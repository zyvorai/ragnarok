// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Activity, AlertTriangle, RotateCw, FileDown, ShieldCheck } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { useConfirm } from "@/hooks/useConfirm";
import { useToastStore } from "@/stores/toast";
import { getApiErrorMessage } from "@/utils/apiError";
import {
  getGuestkitAgentState,
  requestGuestkitRestartUnit,
  requestGuestkitSupportBundle,
} from "@/services/api";
import type { GuestkitAgentState } from "@/types";

interface GuestkitAgentCardProps {
  vmId: string;
}

const HEALTH_COLOR: Record<string, string> = {
  healthy: "text-success bg-success/10",
  degraded: "text-warning bg-warning/10",
  unhealthy: "text-danger bg-danger/10",
  unknown: "text-slate-400 bg-slate-700/30",
};

export default function GuestkitAgentCard({ vmId }: GuestkitAgentCardProps) {
  const [state, setState] = useState<GuestkitAgentState | null>(null);
  const [loading, setLoading] = useState(true);
  const [busyUnit, setBusyUnit] = useState<string | null>(null);
  const [busyBundle, setBusyBundle] = useState(false);
  const { confirm, confirmDialog } = useConfirm();
  const addToast = useToastStore((s) => s.addToast);

  const load = useCallback(() => {
    let cancelled = false;
    getGuestkitAgentState(vmId)
      .then((data) => {
        if (!cancelled) setState(data);
      })
      .catch(() => {
        if (!cancelled) setState(null);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [vmId]);

  useEffect(() => load(), [load]);

  if (loading) return <LoadingSpinner message="Loading guest agent state..." />;

  if (!state) {
    return (
      <div className="card-surface border-slate-700/50 p-4">
        <div className="flex items-center gap-3">
          <Activity className="h-5 w-5 text-slate-500 shrink-0" />
          <div>
            <h3 className="text-white font-medium text-sm">Ephemera Guest Agent</h3>
            <p className="text-slate-400 text-xs mt-1">
              Not registered yet — the agent installs automatically on first boot and reports
              in shortly after.
            </p>
          </div>
        </div>
      </div>
    );
  }

  const heartbeat = state.heartbeat;
  const health = state.report?.guest_health;
  const connected = !!heartbeat;
  const failedUnits = health?.critical_services ?? [];
  const level = health?.guest_health ?? "unknown";

  const restartUnit = async (unitName: string) => {
    const ok = await confirm(`Restart the "${unitName}" service inside this VM?`, {
      title: "Restart service",
    });
    if (!ok) return;
    setBusyUnit(unitName);
    try {
      const { request } = await requestGuestkitRestartUnit(state.agent_id, unitName);
      if (request.status === "pending") {
        addToast(`Restart of ${unitName} queued for approval`, "success");
      } else if (request.status === "completed") {
        addToast(`${unitName} restarted`, "success");
        load();
      } else {
        addToast(`Restart of ${unitName} failed`, "error");
      }
    } catch (err) {
      addToast(getApiErrorMessage(err, `Failed to request restart of ${unitName}`), "error");
    } finally {
      setBusyUnit(null);
    }
  };

  const collectBundle = async () => {
    setBusyBundle(true);
    try {
      const { request } = await requestGuestkitSupportBundle(state.agent_id);
      if (request.status === "pending") {
        addToast("Support bundle collection queued for approval", "success");
      } else if (request.status === "completed") {
        addToast("Support bundle collected", "success");
      } else {
        addToast("Support bundle collection failed", "error");
      }
    } catch (err) {
      addToast(getApiErrorMessage(err, "Failed to request support bundle"), "error");
    } finally {
      setBusyBundle(false);
    }
  };

  return (
    <div className="space-y-4 animate-fade-in">
      {confirmDialog}

      <div className="flex items-center gap-2 mb-2">
        <Activity className="h-4 w-4 text-primary-400" />
        <h3 className="text-white font-medium text-sm">Ephemera Guest Agent</h3>
        <span
          className={`inline-flex items-center px-2 py-0.5 rounded-full text-[10px] ${
            connected ? "bg-success/10 text-success" : "bg-slate-700/30 text-slate-400"
          }`}
        >
          {connected ? "Connected" : "Registered, awaiting heartbeat"}
        </span>
        {health && (
          <span
            className={`inline-flex items-center px-2 py-0.5 rounded-full text-[10px] capitalize ${
              HEALTH_COLOR[level] ?? HEALTH_COLOR.unknown
            }`}
          >
            {level}
            {typeof health.score === "number" && ` · ${health.score}/100`}
          </span>
        )}
      </div>

      <div className="card-surface p-4">
        <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3">Agent</h3>
        <div className="grid grid-cols-2 gap-3">
          <div>
            <span className="text-[10px] text-slate-600">Hostname</span>
            <div className="text-sm text-white font-medium">
              {health?.vm_hostname || state.hostname}
            </div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">Version</span>
            <div className="text-sm text-slate-300 font-mono">{state.agent_version}</div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">systemd state</span>
            <div className="text-sm text-slate-300">{health?.systemd_state || "—"}</div>
          </div>
          <div>
            <span className="text-[10px] text-slate-600">Last seen</span>
            <div className="text-sm text-slate-300">
              {state.last_seen_at ? new Date(state.last_seen_at).toLocaleString() : "—"}
            </div>
          </div>
        </div>
      </div>

      {failedUnits.length > 0 && (
        <div className="card-surface p-4">
          <h3 className="text-xs text-slate-500 uppercase tracking-wider mb-3 flex items-center gap-2">
            <AlertTriangle className="h-3.5 w-3.5 text-warning" />
            Failed Units
          </h3>
          <div className="space-y-2">
            {failedUnits.map((svc) => (
              <div
                key={svc.name}
                className="flex items-center justify-between rounded p-2 bg-slate-800/40 border border-slate-700/30"
              >
                <div>
                  <span className="text-sm text-white font-medium font-mono">{svc.name}</span>
                  <div className="text-xs text-slate-500">{svc.reason}</div>
                </div>
                <button
                  type="button"
                  onClick={() => restartUnit(svc.name)}
                  disabled={busyUnit === svc.name}
                  className="btn-secondary text-xs px-2 py-1 flex items-center gap-1 disabled:opacity-50"
                >
                  <RotateCw className="h-3 w-3" />
                  Restart
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="card-surface p-4 flex items-center justify-between">
        <div className="flex items-center gap-2">
          <ShieldCheck className="h-4 w-4 text-primary-400" />
          <span className="text-sm text-slate-300">Support bundle</span>
        </div>
        <button
          type="button"
          onClick={collectBundle}
          disabled={busyBundle}
          className="btn-secondary text-xs px-2 py-1 flex items-center gap-1 disabled:opacity-50"
        >
          <FileDown className="h-3 w-3" />
          Collect
        </button>
      </div>
    </div>
  );
}
