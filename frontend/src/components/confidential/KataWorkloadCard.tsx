// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useCallback, useEffect, useState } from "react";
import { Box, Layers, Play, Plus, Trash2 } from "lucide-react";
import { Link } from "react-router-dom";
import { createKataWorkload, getKataTemplates } from "@/services/api";

interface SidecarRow {
  name: string;
  image: string;
}

interface Props {
  defaultPool?: string;
  defaultNamespace?: string;
}

const ANNOTATION_PRESETS: { label: string; key: string; value: string }[] = [
  {
    label: "Sandbox vCPUs",
    key: "io.katacontainers.config.hypervisor.default_vcpus",
    value: "2",
  },
  {
    label: "Sandbox memory (MiB)",
    key: "io.katacontainers.config.hypervisor.default_memory",
    value: "2048",
  },
  {
    label: "CRI-O sandbox",
    key: "io.kubernetes.cri-o.ContainerType",
    value: "sandbox",
  },
];

export default function KataWorkloadCard({
  defaultPool = "pool-ai-gpu-snp",
  defaultNamespace = "ragnarok-vms",
}: Props) {
  const [name, setName] = useState("");
  const [namespace, setNamespace] = useState(defaultNamespace);
  const [image, setImage] = useState("busybox:1.36");
  const [pool, setPool] = useState(defaultPool);
  const [gpuCount, setGpuCount] = useState("0");
  const [multiMode, setMultiMode] = useState(false);
  const [sidecars, setSidecars] = useState<SidecarRow[]>([]);
  const [annotations, setAnnotations] = useState<Record<string, string>>({});
  const [templates, setTemplates] = useState<
    {
      id: string;
      name: string;
      runtimePoolRef: string;
      gpuCount: number;
      image: string;
      containers: { name: string; image: string; command?: string[] }[];
      annotations: Record<string, string>;
    }[]
  >([]);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);

  const loadTemplates = useCallback(async () => {
    try {
      const rows = await getKataTemplates();
      setTemplates(rows);
    } catch {
      setTemplates([]);
    }
  }, []);

  useEffect(() => {
    void loadTemplates();
  }, [loadTemplates]);

  const applyTemplate = (id: string) => {
    const t = templates.find((x) => x.id === id);
    if (!t) return;
    setPool(t.runtimePoolRef);
    setImage(t.image);
    setGpuCount(String(t.gpuCount));
    setAnnotations(t.annotations ?? {});
    if (t.containers.length > 0) {
      setMultiMode(true);
      setSidecars(
        t.containers.map((c) => ({
          name: c.name,
          image: c.image,
        })),
      );
    } else {
      setMultiMode(false);
      setSidecars([]);
    }
    setMsg(`Applied template ${t.name}`);
    setErr(null);
  };

  const addSidecar = () => {
    setSidecars((rows) => [...rows, { name: `sidecar-${rows.length + 1}`, image: "" }]);
  };

  const applyPreset = (key: string, value: string) => {
    setAnnotations((a) => ({ ...a, [key]: value }));
  };

  const submit = async () => {
    setBusy(true);
    setErr(null);
    setMsg(null);
    try {
      const containers =
        multiMode && sidecars.length > 0
          ? [
              {
                name: "workload",
                image: image.trim(),
                command: ["sleep", "3600"],
              },
              ...sidecars
                .filter((s) => s.name.trim() && s.image.trim())
                .map((s) => ({
                  name: s.name.trim(),
                  image: s.image.trim(),
                })),
            ]
          : undefined;

      const res = await createKataWorkload({
        name: name.trim(),
        namespace: namespace.trim(),
        image: image.trim(),
        runtimePoolRef: pool.trim(),
        gpuCount: Number(gpuCount) || 0,
        command: multiMode ? undefined : ["sleep", "3600"],
        containers,
        annotations: Object.keys(annotations).length ? annotations : undefined,
      });
      const extra =
        res.containerCount && res.containerCount > 1
          ? ` · ${res.containerCount} containers`
          : "";
      setMsg(`Created pod ${res.name} in ${res.namespace} (${res.runtimeClass})${extra}`);
    } catch (e) {
      setErr(e instanceof Error ? e.message : "Create failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="rounded-lg card-surface border-violet-500/20 p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <Box className="h-5 w-5 text-violet-400" />
        Kata confidential workload
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        K2 multi-container pods via{" "}
        <code className="text-xs">POST /confidential/kata/workloads</code>.{" "}
        <Link to="/confidential" className="text-violet-300 hover:underline text-xs">
          View inventory
        </Link>
      </p>

      {templates.length > 0 && (
        <div className="mb-3">
          <label className="text-xs text-slate-500 block mb-1">K3 template</label>
          <select
            className="input-field text-sm w-full"
            defaultValue=""
            onChange={(e) => {
              if (e.target.value) applyTemplate(e.target.value);
              e.target.value = "";
            }}
          >
            <option value="">Pick SNP / TDX / GPU template…</option>
            {templates.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name} ({t.tee})
              </option>
            ))}
          </select>
        </div>
      )}

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 mb-3">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="pod name"
          className="input-field text-sm"
        />
        <input
          value={namespace}
          onChange={(e) => setNamespace(e.target.value)}
          placeholder="namespace"
          className="input-field text-sm"
        />
        <input
          value={image}
          onChange={(e) => setImage(e.target.value)}
          placeholder="primary container image"
          className="input-field text-sm sm:col-span-2"
        />
        <input
          value={pool}
          onChange={(e) => setPool(e.target.value)}
          placeholder="runtime pool"
          className="input-field text-sm"
        />
        <input
          value={gpuCount}
          onChange={(e) => setGpuCount(e.target.value)}
          placeholder="GPU count"
          type="number"
          min={0}
          className="input-field text-sm"
        />
      </div>

      <div className="flex flex-wrap gap-2 mb-3">
        <button
          type="button"
          onClick={() => setMultiMode((v) => !v)}
          className={`text-xs px-2 py-1 rounded border ${
            multiMode
              ? "border-violet-500 text-violet-200 bg-violet-900/30"
              : "border-primary-700/30 text-slate-400"
          }`}
        >
          <Layers className="inline h-3 w-3 mr-1" />
          Multi-container (K2)
        </button>
        {ANNOTATION_PRESETS.map((p) => (
          <button
            key={p.key}
            type="button"
            onClick={() => applyPreset(p.key, p.value)}
            className="text-[10px] px-2 py-0.5 rounded border border-primary-700/30 text-slate-400 hover:text-violet-200"
          >
            {p.label}
          </button>
        ))}
      </div>

      {multiMode && (
        <div className="mb-3 space-y-2">
          <div className="flex items-center justify-between">
            <span className="text-xs text-slate-500">Sidecar containers</span>
            <button
              type="button"
              onClick={addSidecar}
              className="text-xs text-violet-300 flex items-center gap-1"
            >
              <Plus className="h-3 w-3" /> Add sidecar
            </button>
          </div>
          {sidecars.map((s, i) => (
            <div key={i} className="flex gap-2">
              <input
                value={s.name}
                onChange={(e) =>
                  setSidecars((rows) =>
                    rows.map((r, j) => (j === i ? { ...r, name: e.target.value } : r)),
                  )
                }
                placeholder="name"
                className="input-field text-xs flex-1"
              />
              <input
                value={s.image}
                onChange={(e) =>
                  setSidecars((rows) =>
                    rows.map((r, j) => (j === i ? { ...r, image: e.target.value } : r)),
                  )
                }
                placeholder="image"
                className="input-field text-xs flex-[2]"
              />
              <button
                type="button"
                onClick={() => setSidecars((rows) => rows.filter((_, j) => j !== i))}
                className="text-red-400 p-1"
                aria-label="Remove sidecar"
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      <button
        type="button"
        disabled={busy || !name.trim()}
        onClick={() => void submit()}
        className="inline-flex items-center gap-2 px-3 py-2 rounded bg-violet-600/80 text-sm text-white disabled:opacity-50"
      >
        <Play className="h-4 w-4" />
        Create workload
      </button>
      {msg && <p className="text-sm text-emerald-400 mt-2">{msg}</p>}
      {err && <p className="text-sm text-red-300 mt-2">{err}</p>}
    </div>
  );
}
