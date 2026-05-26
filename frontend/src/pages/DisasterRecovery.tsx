// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Camera, RotateCcw } from "lucide-react";
import {
  listVeleroBackups,
  listVeleroRestores,
  restoreVeleroBackup,
  getBackupPolicies,
  updateBackupPolicy,
  syncVeleroSchedules,
} from "@/services/api";
import type { BackupPolicy } from "@/types";
import { useToastStore } from "@/stores/toast";
import LoadingSpinner from "@/components/ui/LoadingSpinner";

type Step = 1 | 2 | 3;

export default function DisasterRecovery() {
  const addToast = useToastStore((s) => s.addToast);
  const [step, setStep] = useState<Step>(1);
  const [loading, setLoading] = useState(true);
  const [velero, setVelero] = useState<
    Array<{ name: string; namespace: string; phase?: string; created_at?: string }>
  >([]);
  const [restores, setRestores] = useState<
    Array<{ name: string; namespace: string; phase?: string; created_at?: string }>
  >([]);
  const [policies, setPolicies] = useState<BackupPolicy[]>([]);
  const [selectedBackup, setSelectedBackup] = useState("");
  const [targetNs, setTargetNs] = useState("default");
  const [restoring, setRestoring] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const [b, r, p] = await Promise.all([
        listVeleroBackups().catch(() => []),
        listVeleroRestores().catch(() => []),
        getBackupPolicies().catch(() => []),
      ]);
      setVelero(b);
      setRestores(r);
      setPolicies(p);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const runRestore = async () => {
    if (!selectedBackup) return;
    setRestoring(true);
    try {
      const res = await restoreVeleroBackup({
        backup_name: selectedBackup,
        namespace: targetNs,
      });
      addToast(`Restore started: ${res.restore_name}`, "success");
      setStep(3);
      await load();
    } catch {
      addToast("Velero restore failed", "error");
    } finally {
      setRestoring(false);
    }
  };

  if (loading) return <LoadingSpinner message="Loading DR data…" />;

  return (
    <div className="space-y-6 max-w-3xl">
      <div>
        <h2 className="text-2xl font-bold text-white flex items-center gap-2">
          <Camera className="h-6 w-6 text-primary-400" />
          Disaster recovery wizard
        </h2>
        <p className="text-sm text-slate-400 mt-1">
          Restore cluster state from Velero backups or tune S3 backup policies.
        </p>
      </div>

      <div className="flex gap-2 text-xs">
        {[1, 2, 3].map((n) => (
          <span
            key={n}
            className={`px-2 py-1 rounded ${step === n ? "bg-primary-500/30 text-primary-300" : "bg-surface-100 text-slate-500"}`}
          >
            Step {n}
          </span>
        ))}
      </div>

      {step === 1 && (
        <div className="glass-card p-4 rounded-lg border border-primary-700/20">
          <h3 className="text-white text-sm font-semibold mb-3">Select Velero backup</h3>
          {velero.length === 0 ? (
            <p className="text-slate-500 text-sm">No Velero backups found in the cluster.</p>
          ) : (
            <ul className="space-y-2 max-h-64 overflow-y-auto">
              {velero.map((v) => (
                <li key={v.name}>
                  <label className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer">
                    <input
                      type="radio"
                      name="backup"
                      checked={selectedBackup === v.name}
                      onChange={() => setSelectedBackup(v.name)}
                    />
                    <span className="font-mono">{v.name}</span>
                    <span className="text-slate-500">{v.phase}</span>
                  </label>
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            disabled={!selectedBackup}
            onClick={() => setStep(2)}
            className="mt-4 px-3 py-1.5 text-sm bg-primary-500 text-white rounded disabled:opacity-40"
          >
            Next
          </button>
        </div>
      )}

      {step === 2 && (
        <div className="glass-card p-4 rounded-lg border border-primary-700/20">
          <h3 className="text-white text-sm font-semibold mb-3">Confirm restore target</h3>
          <label className="block text-sm text-slate-400 mb-1">Target namespace</label>
          <input
            className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-white text-sm mb-4"
            value={targetNs}
            onChange={(e) => setTargetNs(e.target.value)}
          />
          <p className="text-xs text-slate-500 mb-4">
            Restoring backup <span className="font-mono text-slate-300">{selectedBackup}</span>
          </p>
          <div className="flex gap-2">
            <button type="button" onClick={() => setStep(1)} className="px-3 py-1.5 text-sm text-slate-400">
              Back
            </button>
            <button
              type="button"
              disabled={restoring}
              onClick={() => void runRestore()}
              className="px-3 py-1.5 text-sm bg-amber-600 text-white rounded flex items-center gap-1"
            >
              <RotateCcw className="h-3.5 w-3.5" />
              {restoring ? "Starting…" : "Start restore"}
            </button>
          </div>
        </div>
      )}

      {step === 3 && (
        <div className="glass-card p-4 rounded-lg border border-primary-700/20">
          <h3 className="text-white text-sm font-semibold mb-3">Restore jobs</h3>
          <ul className="text-sm text-slate-300 space-y-1">
            {restores.map((r) => (
              <li key={r.name} className="font-mono">
                {r.name} — {r.phase || "pending"}
              </li>
            ))}
          </ul>
          <button type="button" onClick={() => setStep(1)} className="mt-4 text-sm text-primary-400">
            Run another restore
          </button>
        </div>
      )}

      <div className="glass-card p-4 rounded-lg border border-primary-700/20 text-sm text-slate-400">
        <h3 className="text-white text-sm font-semibold mb-2">Velero prerequisites</h3>
        <p>Install Velero in the cluster and configure a BackupStorageLocation. Enabled backup policies sync to Velero Schedule CRs every 5 minutes.</p>
        <button
          type="button"
          className="mt-2 text-xs text-primary-400"
          onClick={async () => {
            try {
              await syncVeleroSchedules();
              addToast("Velero schedules synced", "success");
            } catch {
              addToast("Sync failed — is Velero installed?", "error");
            }
          }}
        >
          Sync schedules now
        </button>
      </div>

      <div className="glass-card p-4 rounded-lg border border-primary-700/20">
        <h3 className="text-white text-sm font-semibold mb-3">Backup policies (quick edit)</h3>
        {policies.length === 0 ? (
          <p className="text-slate-500 text-sm">No policies — create one on Platform → Backups.</p>
        ) : (
          policies.map((p) => (
            <div key={p.id} className="flex items-center justify-between py-2 border-b border-primary-700/10">
              <span className="text-sm text-white">{p.name}</span>
              <button
                type="button"
                className="text-xs text-primary-400"
                onClick={async () => {
                  try {
                    await updateBackupPolicy(p.id, { enabled: !p.enabled });
                    addToast(`${p.name} ${p.enabled ? "disabled" : "enabled"}`, "success");
                    await load();
                  } catch {
                    addToast("Update failed", "error");
                  }
                }}
              >
                {p.enabled ? "Disable" : "Enable"}
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
