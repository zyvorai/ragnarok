// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Lock, Plus, Trash2, ShieldAlert, AlertTriangle } from "lucide-react";
import {
  getSecurityGroups,
  createSecurityGroup,
  deleteSecurityGroup,
  addSecurityGroupRule,
  deleteSecurityGroupRule,
  getSecurityGroupCapabilities,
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
import type {
  SecurityGroup,
  SecurityGroupCapabilities,
  SecurityGroupDirection,
  SecurityGroupProtocol,
} from "@/types";

const DIRECTIONS: SecurityGroupDirection[] = ["ingress", "egress"];
const PROTOCOLS: SecurityGroupProtocol[] = ["tcp", "udp", "icmp", "all"];

export default function SecurityGroups() {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [ns, setNs] = useState("");
  const [groups, setGroups] = useState<SecurityGroup[]>([]);
  const [capabilities, setCapabilities] = useState<SecurityGroupCapabilities | null>(null);
  const [loading, setLoading] = useState(true);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  const [newName, setNewName] = useState("");
  const [newNamespace, setNewNamespace] = useState("default");
  const [newDescription, setNewDescription] = useState("");

  const [ruleDirection, setRuleDirection] = useState<SecurityGroupDirection>("ingress");
  const [ruleProtocol, setRuleProtocol] = useState<SecurityGroupProtocol>("tcp");
  const [rulePortMin, setRulePortMin] = useState("");
  const [rulePortMax, setRulePortMax] = useState("");
  const [ruleCidr, setRuleCidr] = useState("0.0.0.0/0");
  const [ruleDescription, setRuleDescription] = useState("");

  const load = async () => {
    setLoading(true);
    try {
      setGroups(await getSecurityGroups(ns || undefined));
    } catch {
      addToast("Failed to load security groups", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
    getSecurityGroupCapabilities(ns || undefined)
      .then(setCapabilities)
      .catch(() => setCapabilities(null));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ns]);

  const selected = groups.find((g) => g.id === selectedId) ?? null;

  const handleCreate = async () => {
    if (!newName.trim() || !newNamespace.trim()) return;
    try {
      const group = await createSecurityGroup({
        name: newName.trim(),
        namespace: newNamespace.trim(),
        description: newDescription.trim() || undefined,
        rules: [],
      });
      addToast(`Security group '${group.name}' created`, "success");
      setNewName("");
      setNewDescription("");
      setSelectedId(group.id);
      await load();
    } catch {
      addToast("Create failed", "error");
    }
  };

  const handleDelete = async (group: SecurityGroup) => {
    if (!(await confirm(`Delete security group '${group.name}'?`, { destructive: true }))) return;
    try {
      await deleteSecurityGroup(group.id);
      if (selectedId === group.id) setSelectedId(null);
      addToast("Deleted", "success");
      await load();
    } catch {
      addToast(
        "Delete failed -- it may still be attached to a VM (detach first)",
        "error",
      );
    }
  };

  const handleAddRule = async () => {
    if (!selected) return;
    try {
      await addSecurityGroupRule(selected.id, {
        direction: ruleDirection,
        protocol: ruleProtocol,
        port_min: rulePortMin ? Number(rulePortMin) : undefined,
        port_max: rulePortMax ? Number(rulePortMax) : undefined,
        cidr: ruleCidr.trim() || undefined,
        description: ruleDescription.trim() || undefined,
      });
      addToast("Rule added", "success");
      setRulePortMin("");
      setRulePortMax("");
      setRuleDescription("");
      await load();
    } catch {
      addToast("Failed to add rule (check port range)", "error");
    }
  };

  const handleDeleteRule = async (ruleId: string) => {
    if (!selected) return;
    try {
      await deleteSecurityGroupRule(selected.id, ruleId);
      addToast("Rule removed", "success");
      await load();
    } catch {
      addToast("Failed to remove rule", "error");
    }
  };

  const totalRules = groups.reduce((sum, g) => sum + g.rules.length, 0);
  const showEnforcementWarning =
    capabilities !== null && !capabilities.network_policy_enforced && !capabilities.cilium_enforced;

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
        title="Security groups"
        subtitle="Named, reusable firewall rule sets attachable to multiple VMs"
        icon={<Lock className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
        actions={
          <input
            className={`${INPUT_FIELD_CLASS} max-w-[10rem] text-sm`}
            placeholder="Namespace filter"
            value={ns}
            onChange={(e) => setNs(e.target.value)}
            aria-label="Namespace filter"
          />
        }
      />

      {showEnforcementWarning && (
        <div className="flex items-start gap-2 rounded-lg border border-amber-600/40 bg-amber-500/10 px-4 py-3 text-sm text-amber-300">
          <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5" />
          <span>
            This cluster's CNI doesn't appear to support NetworkPolicy or Cilium enforcement --
            attached security groups will not actually restrict traffic. Rules are still saved
            and will take effect if enforcement becomes available.
          </span>
        </div>
      )}

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-3">
        <StatTile label="Groups" value={groups.length} hint={`Namespace: ${ns || "all"}`} icon={Lock} tone="info" />
        <StatTile label="Total rules" value={totalRules} hint="Across all groups" icon={ShieldAlert} />
        <StatTile
          label="Enforcement"
          value={capabilities?.network_policy_enforced || capabilities?.cilium_enforced ? "Available" : "Unknown"}
          hint={capabilities?.cilium_enforced ? "Cilium detected" : "Plain NetworkPolicy"}
          icon={ShieldAlert}
        />
      </div>

      <SectionCard
        title="New security group"
        description="Create an empty group, then add rules below."
        icon={<Plus className="h-4 w-4" />}
      >
        <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-end gap-2 !p-4`}>
          <div>
            <label className="text-xs text-slate-500">Name</label>
            <input
              className="input-field mt-1 block text-sm"
              placeholder="web-servers"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
            />
          </div>
          <div>
            <label className="text-xs text-slate-500">Namespace</label>
            <input
              className="input-field mt-1 block text-sm"
              value={newNamespace}
              onChange={(e) => setNewNamespace(e.target.value)}
            />
          </div>
          <div className="flex-1 min-w-[10rem]">
            <label className="text-xs text-slate-500">Description (optional)</label>
            <input
              className="input-field mt-1 block w-full text-sm"
              value={newDescription}
              onChange={(e) => setNewDescription(e.target.value)}
            />
          </div>
          <button
            type="button"
            onClick={() => void handleCreate()}
            className="flex items-center gap-1 rounded bg-primary-500 px-3 py-1.5 text-sm text-white"
          >
            <Plus className="h-4 w-4" />
            Create
          </button>
        </div>
      </SectionCard>

      <div className="grid gap-4 md:grid-cols-2">
        <SectionCard
          title="Groups"
          description="Select a group to view or edit its rules."
          icon={<Lock className="h-4 w-4" />}
        >
          {groups.length === 0 ? (
            <p className="py-8 text-center text-sm text-[var(--ed-ink-secondary)]">
              No security groups yet.
            </p>
          ) : (
            <DataTableShell>
              <table className="w-full text-sm">
                <thead>
                  <tr>
                    <th className={TABLE_TH_CLASS}>Name</th>
                    <th className={TABLE_TH_CLASS}>Namespace</th>
                    <th className={TABLE_TH_CLASS}>Rules</th>
                    <th className={TABLE_TH_CLASS} />
                  </tr>
                </thead>
                <tbody>
                  {groups.map((g) => (
                    <tr key={g.id} className="table-row-hover border-t border-primary-700/10">
                      <td className="px-6 py-2">
                        <button
                          type="button"
                          className="font-medium text-primary-400 hover:underline"
                          onClick={() => setSelectedId(g.id)}
                        >
                          {g.name}
                        </button>
                      </td>
                      <td className="px-6 py-2 text-slate-400">{g.namespace}</td>
                      <td className="px-6 py-2 text-slate-400">{g.rules.length}</td>
                      <td className="px-6 py-2 text-right">
                        <button
                          type="button"
                          className="text-red-400"
                          onClick={() => void handleDelete(g)}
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
          title={selected ? `Rules: ${selected.name}` : "Rules"}
          description={selected ? selected.description || "No description" : "Select a group to manage its rules"}
          icon={<ShieldAlert className="h-4 w-4" />}
        >
          {!selected ? (
            <p className="py-8 text-center text-sm text-[var(--ed-ink-secondary)]">
              Select a group from the list.
            </p>
          ) : (
            <div className="space-y-3">
              {selected.rules.length === 0 ? (
                <p className="text-sm text-[var(--ed-ink-secondary)]">No rules yet -- add one below.</p>
              ) : (
                <ul className="space-y-1.5">
                  {selected.rules.map((r) => (
                    <li
                      key={r.id}
                      className="flex items-center justify-between rounded bg-slate-900/40 px-3 py-1.5 text-xs"
                    >
                      <span className="font-mono text-slate-300">
                        {r.direction} {r.protocol}
                        {r.port_min ? ` ${r.port_min}${r.port_max && r.port_max !== r.port_min ? `-${r.port_max}` : ""}` : ""}{" "}
                        from {r.cidr}
                        {r.description ? ` -- ${r.description}` : ""}
                      </span>
                      <button
                        type="button"
                        className="text-red-400"
                        onClick={() => void handleDeleteRule(r.id)}
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    </li>
                  ))}
                </ul>
              )}

              <div className={`${SURFACE_PANEL_CLASS} space-y-2 !p-3`}>
                <div className="grid grid-cols-2 gap-2">
                  <select
                    className="input-field text-xs"
                    value={ruleDirection}
                    onChange={(e) => setRuleDirection(e.target.value as SecurityGroupDirection)}
                  >
                    {DIRECTIONS.map((d) => (
                      <option key={d} value={d}>
                        {d}
                      </option>
                    ))}
                  </select>
                  <select
                    className="input-field text-xs"
                    value={ruleProtocol}
                    onChange={(e) => setRuleProtocol(e.target.value as SecurityGroupProtocol)}
                  >
                    {PROTOCOLS.map((p) => (
                      <option key={p} value={p}>
                        {p}
                      </option>
                    ))}
                  </select>
                  <input
                    className="input-field text-xs"
                    placeholder="Port min"
                    type="number"
                    value={rulePortMin}
                    onChange={(e) => setRulePortMin(e.target.value)}
                  />
                  <input
                    className="input-field text-xs"
                    placeholder="Port max (optional)"
                    type="number"
                    value={rulePortMax}
                    onChange={(e) => setRulePortMax(e.target.value)}
                  />
                  <input
                    className="input-field col-span-2 text-xs"
                    placeholder="Source/dest CIDR (default 0.0.0.0/0)"
                    value={ruleCidr}
                    onChange={(e) => setRuleCidr(e.target.value)}
                  />
                  <input
                    className="input-field col-span-2 text-xs"
                    placeholder="Description (optional)"
                    value={ruleDescription}
                    onChange={(e) => setRuleDescription(e.target.value)}
                  />
                </div>
                <button
                  type="button"
                  onClick={() => void handleAddRule()}
                  className="flex items-center gap-1 rounded bg-primary-500 px-3 py-1.5 text-xs text-white"
                >
                  <Plus className="h-3.5 w-3.5" />
                  Add rule
                </button>
              </div>
            </div>
          )}
        </SectionCard>
      </div>
      {confirmDialog}
    </EditorialPage>
  );
}
