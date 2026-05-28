// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Network, Plus, Trash2 } from "lucide-react";
import {
  getNetworkPolicies,
  createNetworkPolicy,
  deleteNetworkPolicy,
  getNetworkPolicy,
  dryRunNetworkPolicy,
  replaceNetworkPolicy,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import PageHeader from "@/components/PageHeader";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";
import type { NetworkPolicySummary } from "@/types";

export default function NetworkPolicies() {
  const addToast = useToastStore((s) => s.addToast);
  const [ns, setNs] = useState("default");
  const [policies, setPolicies] = useState<NetworkPolicySummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [newName, setNewName] = useState("");
  const [editorYaml, setEditorYaml] = useState("");
  const [selected, setSelected] = useState("");

  const load = async () => {
    setLoading(true);
    try {
      setPolicies(await getNetworkPolicies(ns || undefined));
    } catch {
      addToast("Failed to load policies", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, [ns]);

  const createDenyIngress = async () => {
    if (!newName) return;
    const body = {
      apiVersion: "networking.k8s.io/v1",
      kind: "NetworkPolicy",
      metadata: { name: newName, namespace: ns },
      spec: {
        podSelector: {},
        policyTypes: ["Ingress"],
        ingress: [],
      },
    };
    try {
      await createNetworkPolicy(body, ns);
      addToast(`Policy ${newName} created`, "success");
      setNewName("");
      await load();
    } catch {
      addToast("Create failed", "error");
    }
  };

  const openEditor = async (name: string) => {
    setSelected(name);
    try {
      const np = await getNetworkPolicy(name, ns);
      setEditorYaml(JSON.stringify(np, null, 2));
    } catch {
      setEditorYaml("");
      addToast("Failed to load policy", "error");
    }
  };

  if (loading) return <LoadingSpinner message="Loading network policies…" />;

  return (
    <div className="space-y-6">
      <PageHeader
        title="Network policy editor"
        subtitle="Create and edit Kubernetes NetworkPolicies"
        icon={<Network className="h-7 w-7 text-primary-400" />}
        onRefresh={load}
        refreshing={loading}
        actions={
          <input
            className={`${INPUT_FIELD_CLASS} max-w-[10rem] text-sm`}
            placeholder="Namespace"
            value={ns}
            onChange={(e) => setNs(e.target.value)}
            aria-label="Namespace"
          />
        }
      />

      <div className="glass-card p-4 rounded-lg border border-primary-700/20 flex flex-wrap gap-2 items-end">
        <div>
          <label className="text-xs text-slate-500">New deny-ingress policy</label>
          <input
            className="input-field text-sm mt-1 block"
            placeholder="policy-name"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
          />
        </div>
        <button
          type="button"
          onClick={() => void createDenyIngress()}
          className="flex items-center gap-1 px-3 py-1.5 text-sm bg-primary-500 text-white rounded"
        >
          <Plus className="h-4 w-4" />
          Create
        </button>
      </div>

      <div className="grid md:grid-cols-2 gap-4">
        <div className="glass-card rounded-lg border border-primary-700/20 overflow-hidden">
          <table className="w-full text-sm">
            <thead>
              <tr>
                <th className="px-3 py-2">Name</th>
                <th className="px-3 py-2">Types</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {policies.map((p) => (
                <tr key={p.name} className="border-t border-primary-700/10">
                  <td className="px-3 py-2">
                    <button
                      type="button"
                      className="text-primary-400 hover:underline font-mono"
                      onClick={() => void openEditor(p.name)}
                    >
                      {p.name}
                    </button>
                  </td>
                  <td className="px-3 py-2 text-slate-400">{p.policy_types.join(", ")}</td>
                  <td className="px-3 py-2 text-right">
                    <button
                      type="button"
                      className="text-red-400"
                      onClick={async () => {
                        if (!confirm(`Delete ${p.name}?`)) return;
                        await deleteNetworkPolicy(p.name, ns);
                        addToast("Deleted", "success");
                        await load();
                      }}
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {policies.length === 0 && (
            <p className="p-4 text-slate-500 text-sm">No policies in this namespace.</p>
          )}
        </div>
        <div className="glass-card p-4 rounded-lg border border-primary-700/20">
          <h3 className="text-white text-sm font-semibold mb-2">
            {selected ? `Policy: ${selected}` : "Select a policy"}
          </h3>
          <textarea
            className="input-field font-mono text-xs h-64 min-h-[16rem] p-2"
            value={editorYaml}
            onChange={(e) => setEditorYaml(e.target.value)}
          />
          {selected && (
            <div className="flex gap-2 mt-2">
              <button
                type="button"
                className="text-xs text-primary-400"
                onClick={async () => {
                  try {
                    const body = JSON.parse(editorYaml) as Record<string, unknown>;
                    await dryRunNetworkPolicy(body, ns);
                    addToast("Dry-run succeeded", "success");
                  } catch {
                    addToast("Dry-run failed (invalid JSON?)", "error");
                  }
                }}
              >
                Dry-run
              </button>
              <button
                type="button"
                className="text-xs text-green-400"
                onClick={async () => {
                  try {
                    const body = JSON.parse(editorYaml) as Record<string, unknown>;
                    await replaceNetworkPolicy(selected, body, ns);
                    addToast("Policy updated", "success");
                    await load();
                  } catch {
                    addToast("Save failed", "error");
                  }
                }}
              >
                Save
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
