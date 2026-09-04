// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Globe, Lock, Plus, Trash2 } from "lucide-react";
import {
  attachSecurityGroupToVm,
  deleteVmExposure,
  detachSecurityGroupFromVm,
  getSecurityGroups,
  getVmExposure,
  getVmSecurityGroups,
  putVmExposure,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";
import type { ExposedPort, ExposureMode, SecurityGroup, VmExposureStatus } from "@/types";

interface VmExposureTabProps {
  vmId: string;
  vmNamespace: string;
}

export default function VmExposureTab({ vmId, vmNamespace }: VmExposureTabProps) {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [attached, setAttached] = useState<SecurityGroup[]>([]);
  const [available, setAvailable] = useState<SecurityGroup[]>([]);
  const [exposure, setExposure] = useState<VmExposureStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [addingGroupId, setAddingGroupId] = useState("");

  const [editingExposure, setEditingExposure] = useState(false);
  const [exposureMode, setExposureMode] = useState<ExposureMode>("nodeport");
  const [exposurePorts, setExposurePorts] = useState<ExposedPort[]>([
    { name: "ssh", port: 22, protocol: "TCP" },
  ]);

  const load = async () => {
    setLoading(true);
    try {
      const [a, av, e] = await Promise.all([
        getVmSecurityGroups(vmId),
        getSecurityGroups(vmNamespace),
        getVmExposure(vmId).catch(() => null),
      ]);
      setAttached(a);
      setAvailable(av);
      setExposure(e);
      if (e) {
        setExposureMode(e.mode);
        setExposurePorts(e.ports);
      }
    } catch {
      addToast("Failed to load exposure/security groups", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [vmId]);

  const attachedIds = new Set(attached.map((g) => g.id));
  const attachableGroups = available.filter((g) => !attachedIds.has(g.id));

  const handleAttach = async () => {
    if (!addingGroupId) return;
    try {
      await attachSecurityGroupToVm(vmId, addingGroupId);
      addToast("Security group attached", "success");
      setAddingGroupId("");
      await load();
    } catch {
      addToast("Failed to attach security group", "error");
    }
  };

  const handleDetach = async (group: SecurityGroup) => {
    if (!(await confirm(`Detach security group '${group.name}'?`))) return;
    try {
      await detachSecurityGroupFromVm(vmId, group.id);
      addToast("Detached", "success");
      await load();
    } catch {
      addToast("Failed to detach security group", "error");
    }
  };

  const handleSaveExposure = async () => {
    const ports = exposurePorts.filter((p) => p.name.trim());
    if (ports.length === 0) {
      addToast("Add at least one port", "error");
      return;
    }
    try {
      await putVmExposure(vmId, { mode: exposureMode, ports });
      addToast("Exposure saved", "success");
      setEditingExposure(false);
      await load();
    } catch {
      addToast("Failed to save exposure", "error");
    }
  };

  const handleRemoveExposure = async () => {
    if (!(await confirm("Remove external exposure for this VM?", { destructive: true }))) return;
    try {
      await deleteVmExposure(vmId);
      addToast("Exposure removed", "success");
      await load();
    } catch {
      addToast("Failed to remove exposure", "error");
    }
  };

  if (loading) {
    return <div className={`${CARD_SURFACE_CLASS} p-6 text-slate-400`}>Loading...</div>;
  }

  return (
    <div className="space-y-4">
      <div className={`${CARD_SURFACE_CLASS} p-6`}>
        <div className="overview-section-header mb-4 flex items-center justify-between">
          <div>
            <p className="section-label">Networking</p>
            <h3 className="section-title !mt-0 flex items-center gap-2">
              <Lock className="h-4 w-4" /> Security groups
            </h3>
          </div>
        </div>
        {attached.length === 0 ? (
          <p className="text-slate-400 text-sm mb-3">
            No security groups attached -- this VM's pod-network traffic is unrestricted by
            ragnarok (cluster-level policies, if any, still apply).
          </p>
        ) : (
          <div className="space-y-2 mb-3">
            {attached.map((g) => (
              <div key={g.id} className="flex items-center justify-between p-3 card-surface">
                <div>
                  <p className="text-white font-medium">{g.name}</p>
                  <p className="text-slate-400 text-sm">
                    {g.rules.length} rule{g.rules.length === 1 ? "" : "s"}
                  </p>
                </div>
                <button type="button" className="text-red-400" onClick={() => void handleDetach(g)}>
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            ))}
          </div>
        )}
        {attachableGroups.length > 0 && (
          <div className="flex items-center gap-2">
            <select
              className="input-field text-sm flex-1"
              value={addingGroupId}
              onChange={(e) => setAddingGroupId(e.target.value)}
            >
              <option value="">Attach a security group...</option>
              {attachableGroups.map((g) => (
                <option key={g.id} value={g.id}>
                  {g.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => void handleAttach()}
              disabled={!addingGroupId}
              className="btn-secondary text-sm px-3 py-1.5 disabled:opacity-50"
            >
              <Plus className="h-4 w-4" />
            </button>
          </div>
        )}
      </div>

      <div className={`${CARD_SURFACE_CLASS} p-6`}>
        <div className="overview-section-header mb-4">
          <p className="section-label">Networking</p>
          <h3 className="section-title !mt-0 flex items-center gap-2">
            <Globe className="h-4 w-4" /> External exposure
          </h3>
        </div>

        {exposure && !editingExposure ? (
          <div className="space-y-3">
            <div className="p-3 card-surface space-y-1">
              <p className="text-white font-medium">
                {exposure.mode === "nodeport" ? "NodePort" : "LoadBalancer"}
                {" -- "}
                {exposure.ready ? "ready" : "provisioning..."}
              </p>
              {exposure.mode === "loadbalancer" && (
                <p className="text-slate-400 text-sm">
                  {exposure.load_balancer_ip
                    ? `Reachable at ${exposure.load_balancer_ip}`
                    : "Waiting for an IP from the pool..."}
                </p>
              )}
              {exposure.mode === "nodeport" && exposure.node_ports && (
                <div className="text-slate-400 text-sm space-y-0.5">
                  {exposure.node_ports.map((np) => (
                    <p key={np.name}>
                      {np.name}: {(exposure.node_addresses ?? ["<node-ip>"]).join(", ")}:{np.node_port}
                    </p>
                  ))}
                </div>
              )}
              <p className="text-slate-500 text-xs">
                Ports: {exposure.ports.map((p) => `${p.name}/${p.port}`).join(", ")}
              </p>
            </div>
            <div className="flex gap-2">
              <button
                type="button"
                className="btn-secondary text-sm px-3 py-1.5"
                onClick={() => setEditingExposure(true)}
              >
                Edit
              </button>
              <button
                type="button"
                className="text-red-400 text-sm px-3 py-1.5"
                onClick={() => void handleRemoveExposure()}
              >
                Remove
              </button>
            </div>
          </div>
        ) : (
          <div className="space-y-2">
            {!exposure && !editingExposure ? (
              <>
                <p className="text-slate-400 text-sm mb-2">
                  Not exposed -- this VM only has a private, NAT'd pod-network address.
                </p>
                <button
                  type="button"
                  className="btn-secondary text-sm px-3 py-1.5"
                  onClick={() => setEditingExposure(true)}
                >
                  Expose ports
                </button>
              </>
            ) : (
              <>
                <select
                  className="input-field text-sm"
                  value={exposureMode}
                  onChange={(e) => setExposureMode(e.target.value as ExposureMode)}
                >
                  <option value="nodeport">NodePort</option>
                  <option value="loadbalancer">LoadBalancer</option>
                </select>
                {exposurePorts.map((p, i) => (
                  <div key={i} className="grid grid-cols-[1fr_5rem_5rem_2rem] gap-2">
                    <input
                      className="input-field text-xs"
                      placeholder="name"
                      value={p.name}
                      onChange={(e) =>
                        setExposurePorts((prev) =>
                          prev.map((pp, idx) => (idx === i ? { ...pp, name: e.target.value } : pp)),
                        )
                      }
                    />
                    <input
                      className="input-field text-xs"
                      type="number"
                      placeholder="port"
                      value={p.port}
                      onChange={(e) =>
                        setExposurePorts((prev) =>
                          prev.map((pp, idx) =>
                            idx === i ? { ...pp, port: Number(e.target.value) } : pp,
                          ),
                        )
                      }
                    />
                    <select
                      className="input-field text-xs"
                      value={p.protocol}
                      onChange={(e) =>
                        setExposurePorts((prev) =>
                          prev.map((pp, idx) =>
                            idx === i ? { ...pp, protocol: e.target.value } : pp,
                          ),
                        )
                      }
                    >
                      <option value="TCP">TCP</option>
                      <option value="UDP">UDP</option>
                    </select>
                    <button
                      type="button"
                      onClick={() =>
                        setExposurePorts((prev) => (prev.length > 1 ? prev.filter((_, idx) => idx !== i) : prev))
                      }
                      disabled={exposurePorts.length <= 1}
                      className="text-red-400 disabled:opacity-30"
                    >
                      &times;
                    </button>
                  </div>
                ))}
                <div className="flex gap-2">
                  <button
                    type="button"
                    className="btn-secondary text-xs px-3 py-1.5"
                    onClick={() =>
                      setExposurePorts((prev) => [...prev, { name: "", port: 80, protocol: "TCP" }])
                    }
                  >
                    + Add port
                  </button>
                  <button
                    type="button"
                    className="rounded bg-primary-500 px-3 py-1.5 text-xs text-white"
                    onClick={() => void handleSaveExposure()}
                  >
                    Save
                  </button>
                  {exposure && (
                    <button
                      type="button"
                      className="text-xs text-slate-400"
                      onClick={() => setEditingExposure(false)}
                    >
                      Cancel
                    </button>
                  )}
                </div>
              </>
            )}
          </div>
        )}
      </div>
      {confirmDialog}
    </div>
  );
}
