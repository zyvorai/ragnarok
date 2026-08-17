// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Play, Timer } from "lucide-react";
import { createEphemeraVm, getEphemeraNodes } from "@/services/api";
import type { EphemeraNodeInfo } from "@/types";

interface Props {
  defaultNamespace?: string;
  onCreated?: () => void;
}

const BACKENDS = ["qemu", "cloud-hypervisor", "firecracker", "auto"];

export default function EphemeraVmCard({ defaultNamespace = "ephemera-vms", onCreated }: Props) {
  const [name, setName] = useState("");
  const [namespace, setNamespace] = useState(defaultNamespace);
  const [node, setNode] = useState("");
  const [backend, setBackend] = useState("qemu");
  const [image, setImage] = useState("");
  const [vcpus, setVcpus] = useState("2");
  const [memoryMib, setMemoryMib] = useState("2048");
  const [ttlSeconds, setTtlSeconds] = useState("3600");
  const [nodes, setNodes] = useState<EphemeraNodeInfo[]>([]);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);

  const loadNodes = useCallback(async () => {
    try {
      const rows = await getEphemeraNodes();
      setNodes(rows);
    } catch {
      setNodes([]);
    }
  }, []);

  useEffect(() => {
    void loadNodes();
  }, [loadNodes]);

  const submit = async () => {
    setBusy(true);
    setErr(null);
    setMsg(null);
    try {
      const res = await createEphemeraVm({
        name: name.trim(),
        namespace: namespace.trim(),
        node,
        backend,
        image: image.trim(),
        vcpus: Number(vcpus) || undefined,
        memoryMib: Number(memoryMib) || undefined,
        ttlSeconds: ttlSeconds.trim() ? Number(ttlSeconds) : undefined,
      });
      setMsg(`Created ${res.name} in ${res.namespace} on ${res.node} (${res.phase})`);
      onCreated?.();
    } catch (e) {
      setErr(e instanceof Error ? e.message : "Create failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="rounded-lg card-surface border-cyan-500/20 p-4">
      <h2 className="text-lg font-semibold text-white flex items-center gap-2 mb-1">
        <Timer className="h-5 w-5 text-cyan-400" />
        Ephemera disposable VM
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Fast, TTL-bound VMs (QEMU / Cloud Hypervisor / Firecracker) via{" "}
        <code className="text-xs">POST /ephemera/vms</code>. No scheduler — pick a node below.
      </p>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 mb-3">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="vm name"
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
          placeholder="image path (staged on the node)"
          className="input-field text-sm sm:col-span-2"
        />
        <select
          value={node}
          onChange={(e) => setNode(e.target.value)}
          className="input-field text-sm"
        >
          <option value="">Select an ephemera-capable node…</option>
          {nodes.map((n) => (
            <option key={n.name} value={n.name} disabled={!n.ready}>
              {n.name} {n.ready ? "" : "(not ready)"}
            </option>
          ))}
        </select>
        <select
          value={backend}
          onChange={(e) => setBackend(e.target.value)}
          className="input-field text-sm"
        >
          {BACKENDS.map((b) => (
            <option key={b} value={b}>
              {b}
            </option>
          ))}
        </select>
        <input
          value={vcpus}
          onChange={(e) => setVcpus(e.target.value)}
          placeholder="vCPUs"
          type="number"
          min={1}
          className="input-field text-sm"
        />
        <input
          value={memoryMib}
          onChange={(e) => setMemoryMib(e.target.value)}
          placeholder="memory (MiB)"
          type="number"
          min={128}
          className="input-field text-sm"
        />
        <input
          value={ttlSeconds}
          onChange={(e) => setTtlSeconds(e.target.value)}
          placeholder="TTL (seconds, blank = unbounded)"
          type="number"
          min={1}
          className="input-field text-sm sm:col-span-2"
        />
      </div>

      {nodes.length === 0 && (
        <p className="text-xs text-amber-300 mb-3">
          No nodes labeled <code>ragnarok.io/ephemera-capable=true</code> found — the
          ephemera-kube DaemonSet must be running on at least one node before VMs can be
          created.
        </p>
      )}

      <button
        type="button"
        disabled={busy || !name.trim() || !node || !image.trim()}
        onClick={() => void submit()}
        className="inline-flex items-center gap-2 px-3 py-2 rounded bg-cyan-600/80 text-sm text-white disabled:opacity-50"
      >
        <Play className="h-4 w-4" />
        Create VM
      </button>
      {msg && <p className="text-sm text-emerald-400 mt-2">{msg}</p>}
      {err && <p className="text-sm text-red-300 mt-2">{err}</p>}
    </div>
  );
}
