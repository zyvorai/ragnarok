// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useState } from "react";
import { Box, Play } from "lucide-react";
import { createKataWorkload } from "@/services/api";

interface Props {
  defaultPool?: string;
  defaultNamespace?: string;
}

export default function KataWorkloadCard({
  defaultPool = "pool-ai-gpu-snp",
  defaultNamespace = "ragnarok-vms",
}: Props) {
  const [name, setName] = useState("");
  const [namespace, setNamespace] = useState(defaultNamespace);
  const [image, setImage] = useState("busybox:1.36");
  const [pool, setPool] = useState(defaultPool);
  const [gpuCount, setGpuCount] = useState("0");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);

  const submit = async () => {
    setBusy(true);
    setErr(null);
    setMsg(null);
    try {
      const res = await createKataWorkload({
        name: name.trim(),
        namespace: namespace.trim(),
        image: image.trim(),
        runtimePoolRef: pool.trim(),
        gpuCount: Number(gpuCount) || 0,
        command: ["sleep", "3600"],
      });
      setMsg(`Created pod ${res.name} in ${res.namespace} (${res.runtimeClass})`);
    } catch (e) {
      setErr(e instanceof Error ? e.message : "Create failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="rounded-lg border border-violet-500/20 bg-surface-100 p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <Box className="h-5 w-5 text-violet-400" />
        Kata confidential workload
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Launch a Kata pod via <code className="text-xs">POST /confidential/kata/workloads</code> with
        runtime pool labels.
      </p>
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 mb-3">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="pod name"
          className="px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white"
        />
        <input
          value={namespace}
          onChange={(e) => setNamespace(e.target.value)}
          placeholder="namespace"
          className="px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white"
        />
        <input
          value={image}
          onChange={(e) => setImage(e.target.value)}
          placeholder="container image"
          className="px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white sm:col-span-2"
        />
        <input
          value={pool}
          onChange={(e) => setPool(e.target.value)}
          placeholder="runtime pool"
          className="px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white"
        />
        <input
          value={gpuCount}
          onChange={(e) => setGpuCount(e.target.value)}
          placeholder="GPU count"
          type="number"
          min={0}
          className="px-3 py-2 bg-surface-50 border border-primary-700/25 rounded text-sm text-white"
        />
      </div>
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
