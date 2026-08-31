// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Network, Plus, Trash2, Shield, FileCode } from "lucide-react";
import {
  getNetworkPolicies,
  createNetworkPolicy,
  deleteNetworkPolicy,
  getNetworkPolicy,
  dryRunNetworkPolicy,
  replaceNetworkPolicy,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import { SkeletonPage } from "@/components/ui/Skeleton";
import { INPUT_FIELD_CLASS, SURFACE_PANEL_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import type { NetworkPolicySummary } from "@/types";

export default function NetworkPolicies() {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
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
    // `load` is redefined every render; re-run only on `ns` changes, not on every render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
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

  const ingressPolicies = policies.filter((p) => p.policy_types.includes("Ingress")).length;
  const egressPolicies = policies.filter((p) => p.policy_types.includes("Egress")).length;

  if (loading) {
    return (
      <EditorialPage>
        <SkeletonPage />
      </EditorialPage>
    );
  }

  return (
    <EditorialPage>
      <PageHeader
        title="Network policy editor"
        subtitle="Create and edit Kubernetes NetworkPolicies"
        icon={<Network className="h-7 w-7" />}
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

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-3">
        <StatTile
          label="Policies"
          value={policies.length}
          hint={`Namespace: ${ns || "all"}`}
          icon={Shield}
          tone="info"
        />
        <StatTile
          label="Ingress rules"
          value={ingressPolicies}
          hint="Policies with ingress type"
          icon={Network}
        />
        <StatTile
          label="Egress rules"
          value={egressPolicies}
          hint="Policies with egress type"
          icon={Network}
        />
      </div>

      <SectionCard
        title="Quick create"
        description="Create a deny-all ingress policy with a single click."
        icon={<Plus className="h-4 w-4" />}
      >
        <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-end gap-2 !p-4`}>
          <div>
            <label className="text-xs text-slate-500">New deny-ingress policy</label>
            <input
              className="input-field mt-1 block text-sm"
              placeholder="policy-name"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
            />
          </div>
          <button
            type="button"
            onClick={() => void createDenyIngress()}
            className="flex items-center gap-1 rounded bg-primary-500 px-3 py-1.5 text-sm text-white"
          >
            <Plus className="h-4 w-4" />
            Create
          </button>
        </div>
      </SectionCard>

      <div className="grid gap-4 md:grid-cols-2">
        <SectionCard
          title="Policy inventory"
          description="Select a policy to edit its manifest."
          icon={<Shield className="h-4 w-4" />}
        >
          {policies.length === 0 ? (
            <p className="py-8 text-center text-sm text-[var(--ed-ink-secondary)]">No policies in this namespace.</p>
          ) : (
            <DataTableShell>
              <table className="w-full text-sm">
                <thead>
                  <tr>
                    <th className={TABLE_TH_CLASS}>Name</th>
                    <th className={TABLE_TH_CLASS}>Types</th>
                    <th className={TABLE_TH_CLASS} />
                  </tr>
                </thead>
                <tbody>
                  {policies.map((p) => (
                    <tr key={p.name} className="table-row-hover border-t border-primary-700/10">
                      <td className="px-6 py-2">
                        <button
                          type="button"
                          className="font-mono text-primary-400 hover:underline"
                          onClick={() => void openEditor(p.name)}
                        >
                          {p.name}
                        </button>
                      </td>
                      <td className="px-6 py-2 text-slate-400">{p.policy_types.join(", ")}</td>
                      <td className="px-6 py-2 text-right">
                        <button
                          type="button"
                          className="text-red-400"
                          onClick={async () => {
                            if (!(await confirm(`Delete ${p.name}?`, { destructive: true }))) return;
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
            </DataTableShell>
          )}
        </SectionCard>

        <SectionCard
          title={selected ? `Policy: ${selected}` : "Policy editor"}
          description="Edit JSON manifest, dry-run, then save."
          icon={<FileCode className="h-4 w-4" />}
        >
          <textarea
            className="input-field h-64 min-h-[16rem] p-2 font-mono text-xs"
            value={editorYaml}
            onChange={(e) => setEditorYaml(e.target.value)}
          />
          {selected && (
            <div className="mt-2 flex gap-2">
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
        </SectionCard>
      </div>
      {confirmDialog}
    </EditorialPage>
  );
}
