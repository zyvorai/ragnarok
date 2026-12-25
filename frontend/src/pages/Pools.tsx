// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import { useConfirm } from "@/hooks/useConfirm";
import { usePermissions } from "@/hooks/usePermissions";
import { createPool, deletePool, listPools } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { getApiErrorMessage } from "@/utils/apiError";
import { INPUT_FIELD_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import type { RuntimePool } from "@/types/kata";

const EMPTY = { name: "", displayName: "", runtimeClass: "", selector: "" };

/** "a=b, c=d" to {a: "b", c: "d"} */
function parseSelector(raw: string): Record<string, string> {
  return Object.fromEntries(
    raw
      .split(",")
      .map((pair) => pair.split("=").map((s) => s.trim()))
      .filter(([k, v]) => k && v),
  );
}

export default function Pools() {
  const { canManagePools } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [pools, setPools] = useState<RuntimePool[]>([]);
  const [form, setForm] = useState(EMPTY);
  const [error, setError] = useState("");

  const load = useCallback(() => {
    setError("");
    listPools()
      .then(setPools)
      .catch((e) => setError(getApiErrorMessage(e, "Could not list pools.")));
  }, []);
  useEffect(load, [load]);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createPool({
        name: form.name,
        displayName: form.displayName || form.name,
        runtimeClass: form.runtimeClass,
        tee: "none",
        gpu: false,
        nodeSelector: parseSelector(form.selector),
      });
      setForm(EMPTY);
      load();
    } catch (err) {
      addToast(getApiErrorMessage(err, "Could not create the pool."), "error");
    }
  };

  const remove = async (name: string) => {
    const ok = await confirm(`Delete ${name}? Running pods are not affected.`, {
      title: "Delete runtime pool",
      confirmLabel: "Delete",
      destructive: true,
    });
    if (!ok) return;
    try {
      await deletePool(name);
      load();
    } catch (err) {
      addToast(getApiErrorMessage(err, "Could not delete the pool."), "error");
    }
  };

  const field = (key: keyof typeof EMPTY, label: string, required = false) => (
    <label className="text-sm">
      {label}
      <input
        className={`${INPUT_FIELD_CLASS} mt-1`}
        value={form[key]}
        required={required}
        onChange={(e) => setForm({ ...form, [key]: e.target.value })}
      />
    </label>
  );

  return (
    <EditorialPage>
      <PageHeader
        title="Runtime pools"
        subtitle="A RuntimeClass plus a node selector. Ready means the class exists and a ready node matches."
        onRefresh={load}
      />
      <SectionCard title="Pools">
        {error && <p role="alert">{error}</p>}
        <table className="w-full text-sm">
          <thead>
            <tr>
              {["Pool", "RuntimeClass", "State", "Nodes", ""].map((h) => (
                <th key={h} className={TABLE_TH_CLASS}>
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {pools.map((p) => (
              <tr key={p.name}>
                <td className="px-6 py-2">
                  {p.displayName} <span className="font-mono opacity-60">{p.name}</span>
                </td>
                <td className="px-6 py-2 font-mono">{p.runtimeClass}</td>
                <td className="px-6 py-2">{p.phase}</td>
                <td className="px-6 py-2">{p.matchingReadyNodes}</td>
                <td className="px-6 py-2">
                  {canManagePools && p.source === "crd" && (
                    <button type="button" className="btn-secondary" onClick={() => remove(p.name)}>
                      Delete
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </SectionCard>
      {canManagePools && (
        <SectionCard title="New pool" description="Needs the RuntimePool CRD from the Helm chart.">
          <form onSubmit={submit} className="grid gap-3 sm:grid-cols-2">
            {field("name", "Name", true)}
            {field("displayName", "Display name")}
            {field("runtimeClass", "RuntimeClass", true)}
            {field("selector", "Node selector (key=value, comma separated)")}
            <div className="sm:col-span-2">
              <button type="submit" className="btn-primary">
                Create pool
              </button>
            </div>
          </form>
        </SectionCard>
      )}
      {confirmDialog}
    </EditorialPage>
  );
}
