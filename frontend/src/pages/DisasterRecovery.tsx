// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Camera, RotateCcw, Shield, Archive } from "lucide-react";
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
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";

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

  const enabledPolicies = policies.filter((p) => p.enabled).length;
  const completedBackups = velero.filter((v) => v.phase === "Completed").length;

  if (loading) return <LoadingSpinner message="Loading DR data…" />;

  return (
    <EditorialPage>
      <PageHeader
        title="Disaster recovery wizard"
        subtitle="Restore cluster state from Velero backups or tune S3 backup policies"
        icon={<Camera className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Velero backups"
          value={velero.length}
          hint={`${completedBackups} completed`}
          icon={Archive}
          tone="info"
        />
        <StatTile
          label="Restore jobs"
          value={restores.length}
          hint="Historical restores"
          icon={RotateCcw}
        />
        <StatTile
          label="Backup policies"
          value={policies.length}
          hint={`${enabledPolicies} enabled`}
          icon={Shield}
          tone={enabledPolicies > 0 ? "success" : "default"}
        />
        <StatTile
          label="Wizard step"
          value={`${step} / 3`}
          hint={step === 1 ? "Select backup" : step === 2 ? "Confirm target" : "Monitor restore"}
          icon={Camera}
        />
      </div>

      <SectionCard
        title="Restore wizard"
        description="Step through backup selection, target confirmation, and restore monitoring."
        icon={<RotateCcw className="h-4 w-4" />}
        actions={
          <div className="flex gap-2">
            {([1, 2, 3] as Step[]).map((n) => (
              <button
                key={n}
                type="button"
                onClick={() => setStep(n)}
                className={`tab-chip text-xs ${step === n ? "tab-chip-active" : ""}`}
              >
                Step {n}
              </button>
            ))}
          </div>
        }
      >
        {step === 1 && (
          <div>
            <h3 className="mb-3 text-sm font-semibold text-white">Select Velero backup</h3>
            {velero.length === 0 ? (
              <p className="text-sm text-[var(--ed-ink-secondary)]">No Velero backups found in the cluster.</p>
            ) : (
              <ul className="max-h-64 space-y-2 overflow-y-auto">
                {velero.map((v) => (
                  <li key={v.name}>
                    <label className="flex cursor-pointer items-center gap-2 text-sm text-slate-300">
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
              className="mt-4 rounded bg-primary-500 px-3 py-1.5 text-sm text-white disabled:opacity-40"
            >
              Next
            </button>
          </div>
        )}

        {step === 2 && (
          <div>
            <h3 className="mb-3 text-sm font-semibold text-white">Confirm restore target</h3>
            <label className="mb-1 block text-sm text-slate-400">Target namespace</label>
            <input
              className={`${INPUT_FIELD_CLASS} mb-4`}
              value={targetNs}
              onChange={(e) => setTargetNs(e.target.value)}
            />
            <p className="mb-4 text-xs text-slate-500">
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
                className="flex items-center gap-1 rounded bg-amber-600 px-3 py-1.5 text-sm text-white"
              >
                <RotateCcw className="h-3.5 w-3.5" />
                {restoring ? "Starting…" : "Start restore"}
              </button>
            </div>
          </div>
        )}

        {step === 3 && (
          <div>
            <h3 className="mb-3 text-sm font-semibold text-white">Restore jobs</h3>
            <ul className="space-y-1 text-sm text-slate-300">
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
      </SectionCard>

      <SectionCard
        title="Velero prerequisites"
        description="Install Velero and configure a BackupStorageLocation before restoring."
        icon={<Shield className="h-4 w-4" />}
      >
        <p className="text-sm text-slate-400">
          Enabled backup policies sync to Velero Schedule CRs every 5 minutes.
        </p>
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
      </SectionCard>

      <SectionCard
        title="Backup policies"
        description="Quick enable/disable for S3 backup policies."
        icon={<Archive className="h-4 w-4" />}
      >
        {policies.length === 0 ? (
          <p className="text-sm text-[var(--ed-ink-secondary)]">No policies — create one on Platform → Backups.</p>
        ) : (
          policies.map((p) => (
            <div key={p.id} className="flex items-center justify-between border-b border-primary-700/10 py-2">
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
      </SectionCard>
    </EditorialPage>
  );
}
