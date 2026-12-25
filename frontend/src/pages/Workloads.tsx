// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import { useConfirm } from "@/hooks/useConfirm";
import { usePermissions } from "@/hooks/usePermissions";
import {
  createWorkload,
  deleteWorkload,
  listTemplates,
  listWorkloads,
  listPools,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { getApiErrorMessage } from "@/utils/apiError";
import { INPUT_FIELD_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import type { RuntimePool, Template, Workload } from "@/types/kata";

const EMPTY = {
  name: "",
  namespace: "default",
  runtimePoolRef: "kata",
  image: "busybox:1.37",
  command: "sleep 3600",
  memoryLimit: "",
  gpuCount: 0,
};

export default function Workloads() {
  const { canWriteKata } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [workloads, setWorkloads] = useState<Workload[]>([]);
  const [pools, setPools] = useState<RuntimePool[]>([]);
  const [templates, setTemplates] = useState<Template[]>([]);
  const [form, setForm] = useState(EMPTY);
  const [error, setError] = useState("");

  const load = useCallback(() => {
    setError("");
    listWorkloads()
      .then(setWorkloads)
      .catch((e) => setError(getApiErrorMessage(e, "Could not list pods.")));
    listPools().then(setPools).catch(() => undefined);
    listTemplates().then(setTemplates).catch(() => undefined);
  }, []);
  useEffect(load, [load]);

  const applyTemplate = (id: string) => {
    const t = templates.find((x) => x.id === id);
    if (!t) return;
    setForm((f) => ({
      ...f,
      runtimePoolRef: t.runtimePoolRef,
      image: t.image,
      command: t.command.join(" "),
      gpuCount: t.gpuCount,
    }));
  };

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const command = form.command.split(" ").filter(Boolean);
    try {
      await createWorkload({
        name: form.name,
        namespace: form.namespace,
        runtimePoolRef: form.runtimePoolRef,
        image: form.image,
        command: command.length ? command : undefined,
        memoryLimit: form.memoryLimit || undefined,
        gpuCount: form.gpuCount || undefined,
      });
      addToast(`Pod ${form.name} created`, "success");
      setForm((f) => ({ ...f, name: "" }));
      load();
    } catch (err) {
      addToast(getApiErrorMessage(err, "Could not create the pod."), "error");
    }
  };

  const remove = async (w: Workload) => {
    const ok = await confirm(`Delete ${w.namespace}/${w.name}?`, {
      title: "Delete pod",
      confirmLabel: "Delete",
      destructive: true,
    });
    if (!ok) return;
    try {
      await deleteWorkload(w.namespace, w.name);
      load();
    } catch (err) {
      addToast(getApiErrorMessage(err, "Could not delete the pod."), "error");
    }
  };

  const field = (key: keyof typeof EMPTY, label: string, required = false) => (
    <label className="text-sm">
      {label}
      <input
        className={`${INPUT_FIELD_CLASS} mt-1`}
        value={String(form[key])}
        required={required}
        onChange={(e) => setForm({ ...form, [key]: e.target.value })}
      />
    </label>
  );

  return (
    <EditorialPage>
      <PageHeader title="Workloads" subtitle="Pods created by Ragnarok." onRefresh={load} />
      <SectionCard title="Pods">
        {error && <p role="alert">{error}</p>}
        {!error && workloads.length === 0 && <p className="text-sm">No pods yet.</p>}
        {workloads.length > 0 && (
          <table className="w-full text-sm">
            <thead>
              <tr>
                {["Namespace", "Name", "Phase", "RuntimeClass", "Node", ""].map((h) => (
                  <th key={h} className={TABLE_TH_CLASS}>
                    {h}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {workloads.map((w) => (
                <tr key={`${w.namespace}/${w.name}`}>
                  <td className="px-6 py-2">{w.namespace}</td>
                  <td className="px-6 py-2 font-mono">{w.name}</td>
                  <td className="px-6 py-2">{w.phase}</td>
                  <td className="px-6 py-2 font-mono">{w.runtimeClass}</td>
                  <td className="px-6 py-2">{w.node ?? "not scheduled"}</td>
                  <td className="px-6 py-2">
                    {canWriteKata && (
                      <button type="button" className="btn-secondary" onClick={() => remove(w)}>
                        Delete
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </SectionCard>
      {canWriteKata && (
        <SectionCard title="New pod">
          <form onSubmit={submit} className="grid gap-3 sm:grid-cols-2">
            <label className="text-sm">
              Template
              <select
                className={`${INPUT_FIELD_CLASS} mt-1`}
                defaultValue=""
                onChange={(e) => applyTemplate(e.target.value)}
              >
                <option value="">None</option>
                {templates.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="text-sm">
              Runtime pool
              <select
                className={`${INPUT_FIELD_CLASS} mt-1`}
                value={form.runtimePoolRef}
                onChange={(e) => setForm({ ...form, runtimePoolRef: e.target.value })}
              >
                {pools.map((p) => (
                  <option key={p.name} value={p.name}>
                    {p.displayName} ({p.phase})
                  </option>
                ))}
              </select>
            </label>
            {field("name", "Name", true)}
            {field("namespace", "Namespace", true)}
            {field("image", "Image", true)}
            {field("command", "Command")}
            {field("memoryLimit", "Memory limit, for example 256Mi")}
            <label className="text-sm">
              GPUs
              <input
                type="number"
                min={0}
                className={`${INPUT_FIELD_CLASS} mt-1`}
                value={form.gpuCount}
                onChange={(e) => setForm({ ...form, gpuCount: Number(e.target.value) })}
              />
            </label>
            <div className="sm:col-span-2">
              <button type="submit" className="btn-primary">
                Create pod
              </button>
            </div>
          </form>
        </SectionCard>
      )}
      {confirmDialog}
    </EditorialPage>
  );
}
