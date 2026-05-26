// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { Cpu, HardDrive, Network, ChevronDown, ChevronRight, RefreshCw, Plus, Trash2 } from "lucide-react";
import api from "@/services/api";

interface HardwareEditorProps {
  vmId: string;
}

interface HardwareInfo {
  cpu: { cores: number; cores_limit: number | null };
  memory: { requested: string; limit: string | null };
  disks: Array<{ name: string; bus: string; volume_type: string; source: string }>;
  interfaces: Array<{ name: string; model: string | null; network: string; has_masquerade: boolean }>;
  running: boolean;
}

export default function HardwareEditor({ vmId }: HardwareEditorProps) {
  const [hw, setHw] = useState<HardwareInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);

  // Section collapse state
  const [cpuOpen, setCpuOpen] = useState(true);
  const [memOpen, setMemOpen] = useState(true);
  const [diskOpen, setDiskOpen] = useState(true);
  const [nicOpen, setNicOpen] = useState(true);

  // Edit state
  const [newCpu, setNewCpu] = useState(1);
  const [newMemory, setNewMemory] = useState("4Gi");
  const [newDiskPvc, setNewDiskPvc] = useState("");
  const [newDiskBus, setNewDiskBus] = useState("virtio");
  const [newNicName, setNewNicName] = useState("");
  const [newNicNetwork, setNewNicNetwork] = useState("default");

  const loadHardware = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.get(`/vms/${vmId}/hardware`);
      setHw(res.data);
      setNewCpu(res.data.cpu.cores);
      setNewMemory(res.data.memory.requested);
    } catch (e: unknown) {
      setError((e as { message?: string })?.message || "Failed to load hardware");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => { loadHardware(); }, [loadHardware]);

  const showStatus = (msg: string) => {
    setStatus(msg);
    setTimeout(() => setStatus(null), 3000);
  };

  const applyCpu = async () => {
    try {
      await api.put(`/vms/${vmId}/hardware/cpu`, { cores: newCpu });
      showStatus(`CPU updated to ${newCpu} cores`);
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  const applyMemory = async () => {
    try {
      await api.put(`/vms/${vmId}/hardware/memory`, { memory: newMemory });
      showStatus(`Memory updated to ${newMemory}`);
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  const addDisk = async () => {
    if (!newDiskPvc) return;
    try {
      await api.post(`/vms/${vmId}/disks`, { volume_name: newDiskPvc, pvc_name: newDiskPvc, bus: newDiskBus });
      showStatus(`Disk ${newDiskPvc} added`);
      setNewDiskPvc("");
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  const removeDisk = async (diskName: string) => {
    try {
      await api.delete(`/vms/${vmId}/disks/${diskName}`);
      showStatus(`Disk ${diskName} removed`);
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  const addInterface = async () => {
    if (!newNicName) return;
    try {
      await api.post(`/vms/${vmId}/hardware/interfaces`, { name: newNicName, network: newNicNetwork });
      showStatus(`Interface ${newNicName} added`);
      setNewNicName("");
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  const removeInterface = async (ifaceName: string) => {
    try {
      await api.delete(`/vms/${vmId}/hardware/interfaces/${ifaceName}`);
      showStatus(`Interface ${ifaceName} removed`);
      loadHardware();
    } catch (e: unknown) {
      showStatus(`Failed: ${(e as { response?: { data?: { error?: string } } })?.response?.data?.error || "unknown error"}`);
    }
  };

  if (loading && !hw) {
    return <div className="flex items-center justify-center py-12"><RefreshCw className="h-5 w-5 animate-spin text-slate-400" /></div>;
  }

  if (error) {
    return <div className="text-red-400 text-sm p-4">{error}</div>;
  }

  if (!hw) return null;

  const Section = ({ title, icon: Icon, open, onToggle, children }: {
    title: string; icon: React.ElementType; open: boolean; onToggle: () => void; children: React.ReactNode;
  }) => (
    <div className="border border-primary-700/20 rounded-lg overflow-hidden">
      <button onClick={onToggle} className="flex items-center gap-2 w-full px-4 py-3 bg-surface-50 hover:bg-surface-100 transition-colors text-left">
        {open ? <ChevronDown className="h-4 w-4 text-slate-400" /> : <ChevronRight className="h-4 w-4 text-slate-400" />}
        <Icon className="h-4 w-4 text-primary-400" />
        <span className="text-sm font-medium text-white">{title}</span>
      </button>
      {open && <div className="p-4 space-y-3">{children}</div>}
    </div>
  );

  return (
    <div className="space-y-4">
      {/* Status message */}
      {status && (
        <div className="px-4 py-2 bg-primary-600/10 border border-primary-600/20 rounded-lg text-sm text-primary-300">
          {status}
        </div>
      )}

      {hw.running && (
        <div className="px-4 py-2 bg-yellow-500/10 border border-yellow-500/20 rounded-lg text-sm text-yellow-400">
          VM is running. CPU/memory changes require a restart to take effect. Disk hot-plug is supported.
        </div>
      )}

      {/* Refresh */}
      <div className="flex justify-end">
        <button onClick={loadHardware} disabled={loading} className="flex items-center gap-1.5 px-3 py-1.5 text-xs text-slate-400 hover:text-white bg-surface-50 rounded-lg hover:bg-surface-100 transition-colors">
          <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} /> Refresh
        </button>
      </div>

      {/* CPU */}
      <Section title={`CPU — ${hw.cpu.cores} core${hw.cpu.cores !== 1 ? "s" : ""}`} icon={Cpu} open={cpuOpen} onToggle={() => setCpuOpen(!cpuOpen)}>
        <div className="flex items-center gap-3">
          <label className="text-xs text-slate-400 w-16">Cores</label>
          <input type="range" min={1} max={64} value={newCpu} onChange={(e) => setNewCpu(Number(e.target.value))}
            className="flex-1 accent-primary-500" />
          <input type="number" min={1} max={64} value={newCpu} onChange={(e) => setNewCpu(Number(e.target.value))}
            className="w-16 bg-surface-200 border border-primary-700/20 rounded px-2 py-1 text-sm text-white text-center" />
          <button onClick={applyCpu} disabled={newCpu === hw.cpu.cores}
            className="px-3 py-1.5 bg-primary-600 text-white text-xs rounded hover:bg-primary-500 transition-colors disabled:opacity-30">
            Apply
          </button>
        </div>
      </Section>

      {/* Memory */}
      <Section title={`Memory — ${hw.memory.requested}`} icon={HardDrive} open={memOpen} onToggle={() => setMemOpen(!memOpen)}>
        <div className="flex items-center gap-3">
          <label className="text-xs text-slate-400 w-16">Size</label>
          <input type="text" value={newMemory} onChange={(e) => setNewMemory(e.target.value)}
            placeholder="e.g. 8Gi, 512Mi"
            className="flex-1 bg-surface-200 border border-primary-700/20 rounded px-3 py-1.5 text-sm text-white" />
          <button onClick={applyMemory} disabled={newMemory === hw.memory.requested}
            className="px-3 py-1.5 bg-primary-600 text-white text-xs rounded hover:bg-primary-500 transition-colors disabled:opacity-30">
            Apply
          </button>
        </div>
      </Section>

      {/* Disks */}
      <Section title={`Disks — ${hw.disks.length}`} icon={HardDrive} open={diskOpen} onToggle={() => setDiskOpen(!diskOpen)}>
        {hw.disks.length > 0 && (
          <div className="space-y-2">
            {hw.disks.map((d) => (
              <div key={d.name} className="flex items-center justify-between px-3 py-2 bg-surface-200 rounded-lg">
                <div className="flex items-center gap-3">
                  <span className="text-sm text-white font-medium">{d.name}</span>
                  <span className="text-xs text-slate-500">{d.volume_type}</span>
                  <span className="text-xs text-slate-500">bus: {d.bus}</span>
                  {d.source && <span className="text-xs text-slate-400 truncate max-w-[200px]">{d.source}</span>}
                </div>
                <button onClick={() => removeDisk(d.name)} title="Remove disk"
                  className="p-1 text-slate-500 hover:text-red-400 transition-colors">
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
        <div className="flex items-center gap-2 pt-2 border-t border-primary-700/20">
          <input type="text" value={newDiskPvc} onChange={(e) => setNewDiskPvc(e.target.value)}
            placeholder="PVC name" className="flex-1 bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white" />
          <select value={newDiskBus} onChange={(e) => setNewDiskBus(e.target.value)}
            className="bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white">
            <option value="virtio">virtio</option>
            <option value="scsi">scsi</option>
            <option value="sata">sata</option>
          </select>
          <button onClick={addDisk} disabled={!newDiskPvc}
            className="flex items-center gap-1 px-3 py-1.5 bg-primary-600 text-white text-xs rounded hover:bg-primary-500 transition-colors disabled:opacity-30">
            <Plus className="h-3 w-3" /> Add
          </button>
        </div>
      </Section>

      {/* Network Interfaces */}
      <Section title={`Interfaces — ${hw.interfaces.length}`} icon={Network} open={nicOpen} onToggle={() => setNicOpen(!nicOpen)}>
        {hw.interfaces.length > 0 && (
          <div className="space-y-2">
            {hw.interfaces.map((i) => (
              <div key={i.name} className="flex items-center justify-between px-3 py-2 bg-surface-200 rounded-lg">
                <div className="flex items-center gap-3">
                  <span className="text-sm text-white font-medium">{i.name}</span>
                  <span className="text-xs text-slate-500">network: {i.network}</span>
                  {i.has_masquerade && <span className="text-xs px-1.5 py-0.5 bg-blue-500/10 text-blue-400 rounded">masquerade</span>}
                </div>
                {i.name !== "default" && (
                  <button onClick={() => removeInterface(i.name)} title="Remove interface"
                    className="p-1 text-slate-500 hover:text-red-400 transition-colors">
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
        <div className="flex items-center gap-2 pt-2 border-t border-primary-700/20">
          <input type="text" value={newNicName} onChange={(e) => setNewNicName(e.target.value)}
            placeholder="Interface name" className="flex-1 bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white" />
          <input type="text" value={newNicNetwork} onChange={(e) => setNewNicNetwork(e.target.value)}
            placeholder="Network" className="w-32 bg-surface-200 border border-primary-700/20 rounded px-2 py-1.5 text-xs text-white" />
          <button onClick={addInterface} disabled={!newNicName}
            className="flex items-center gap-1 px-3 py-1.5 bg-primary-600 text-white text-xs rounded hover:bg-primary-500 transition-colors disabled:opacity-30">
            <Plus className="h-3 w-3" /> Add
          </button>
        </div>
      </Section>
    </div>
  );
}
