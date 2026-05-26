// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import {
  Puzzle,
  Plus,
  Trash2,
  Power,
  PowerOff,
  ExternalLink,
  Shield,
  Cloud,
  ArrowRightLeft,
  BarChart3,
  Network,
  HardDrive,
  Wrench,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import ConfirmDialog from "@/components/ConfirmDialog";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";
import {
  getPlugins,
  registerPlugin,
  unregisterPlugin,
  togglePlugin,
} from "@/services/api";
import type {
  Plugin,
  PluginType,
  PaginatedResponse,
  PluginRegistration,
} from "@/types";

const PLUGIN_TYPES: PluginType[] = [
  "backup_provider",
  "cloud_sync",
  "migration_tool",
  "monitoring_exporter",
  "network_provider",
  "storage_provider",
  "custom",
];

const getPluginTypeIcon = (type: PluginType) => {
  const cls = "h-8 w-8 p-1.5 rounded-lg";
  switch (type) {
    case "backup_provider":
      return <Shield className={`${cls} bg-success/10 text-success`} />;
    case "cloud_sync":
      return <Cloud className={`${cls} bg-info/10 text-info`} />;
    case "migration_tool":
      return <ArrowRightLeft className={`${cls} bg-warning/10 text-warning`} />;
    case "monitoring_exporter":
      return (
        <BarChart3
          className={`${cls} bg-primary-500/10 text-primary-400`}
        />
      );
    case "network_provider":
      return <Network className={`${cls} bg-network/10 text-network`} />;
    case "storage_provider":
      return <HardDrive className={`${cls} bg-disk/10 text-disk`} />;
    default:
      return <Wrench className={`${cls} bg-slate-500/10 text-slate-400`} />;
  }
};

const emptyForm: PluginRegistration = {
  name: "",
  description: "",
  version: "",
  plugin_type: "custom",
  capabilities: [],
  author: "",
  homepage: "",
};

export default function Plugins() {
  const [data, setData] = useState<PaginatedResponse<Plugin> | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showRegisterForm, setShowRegisterForm] = useState(false);
  const [form, setForm] = useState<PluginRegistration>({ ...emptyForm });
  const [capabilitiesInput, setCapabilitiesInput] = useState("");
  const [deleteTarget, setDeleteTarget] = useState<Plugin | null>(null);
  const addToast = useToastStore((s) => s.addToast);
  const { canWriteVm: canWrite } = usePermissions();

  const fetchPlugins = useCallback(async () => {
    try {
      setError(null);
      const result = await getPlugins({ per_page: 200 });
      setData(result);
    } catch (err) {
      const msg =
        err instanceof Error ? err.message : "Failed to load plugins";
      setError(msg);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchPlugins();
  }, [fetchPlugins]);

  usePolling(fetchPlugins, 30000);

  const handleToggle = async (plugin: Plugin) => {
    try {
      const enabled = plugin.status !== "enabled";
      await togglePlugin(plugin.id, enabled);
      addToast(
        `${plugin.name} ${enabled ? "enabled" : "disabled"}`,
        "success",
      );
      await fetchPlugins();
    } catch {
      addToast(`Failed to toggle ${plugin.name}`, "error");
    }
  };

  const handleDelete = async () => {
    if (!deleteTarget) return;
    try {
      await unregisterPlugin(deleteTarget.id);
      addToast(`${deleteTarget.name} unregistered`, "success");
      setDeleteTarget(null);
      await fetchPlugins();
    } catch {
      addToast(`Failed to unregister ${deleteTarget.name}`, "error");
      setDeleteTarget(null);
    }
  };

  const handleRegister = async () => {
    if (!form.name || !form.version || !form.description) {
      addToast("Name, version, and description are required", "error");
      return;
    }
    try {
      const caps = capabilitiesInput
        .split(",")
        .map((c) => c.trim())
        .filter(Boolean);
      const payload: PluginRegistration = {
        ...form,
        capabilities: caps.length > 0 ? caps : undefined,
        author: form.author || undefined,
        homepage: form.homepage || undefined,
      };
      await registerPlugin(payload);
      addToast(`${form.name} registered successfully`, "success");
      setForm({ ...emptyForm });
      setCapabilitiesInput("");
      setShowRegisterForm(false);
      await fetchPlugins();
    } catch {
      addToast("Failed to register plugin", "error");
    }
  };

  if (loading) {
    return (
      <LoadingSpinner
        message="Loading plugins..."
        className="text-slate-400 justify-center py-12"
      />
    );
  }

  const plugins = data?.items ?? [];
  const enabledCount = plugins.filter((p) => p.status === "enabled").length;
  const disabledCount = plugins.filter((p) => p.status !== "enabled").length;

  const inputClass =
    "bg-surface-50 border border-primary-700/20 rounded text-white text-sm px-3 py-1.5 focus:outline-none focus:ring-2 focus:ring-primary-500/50 w-full";

  return (
    <div>
      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-primary-500/20 to-primary-700/20 flex items-center justify-center border border-primary-500/20">
            <Puzzle className="h-5 w-5 text-primary-400" />
          </div>
          <div>
            <h1 className="text-xl font-bold text-white">Extensions</h1>
            <p className="text-xs text-slate-500">
              Manage plugins and integrations
            </p>
          </div>
        </div>
        {canWrite && (
          <button
            onClick={() => setShowRegisterForm(!showRegisterForm)}
            className="flex items-center gap-2 px-3 py-1.5 bg-gradient-to-r from-primary-500 to-primary-600 text-white text-sm rounded-md hover:from-primary-400 hover:to-primary-500 transition-all shadow-md shadow-primary-500/20 font-medium"
            title="Requires vm_write"
          >
            <Plus className="h-3.5 w-3.5" />
            Register Plugin
          </button>
        )}
      </div>

      {/* Stats Row */}
      <div className="grid grid-cols-4 gap-4 mb-6">
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <p className="text-[10px] text-slate-500 uppercase tracking-wider mb-1">
            Total Plugins
          </p>
          <p className="text-2xl font-bold text-white">{plugins.length}</p>
        </div>
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <p className="text-[10px] text-slate-500 uppercase tracking-wider mb-1">
            Enabled
          </p>
          <p className="text-2xl font-bold text-success">{enabledCount}</p>
        </div>
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <p className="text-[10px] text-slate-500 uppercase tracking-wider mb-1">
            Disabled
          </p>
          <p className="text-2xl font-bold text-slate-400">{disabledCount}</p>
        </div>
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <p className="text-[10px] text-slate-500 uppercase tracking-wider mb-1">
            Types Available
          </p>
          <p className="text-2xl font-bold text-primary-400">
            {data?.total ?? 0}
          </p>
        </div>
      </div>

      {/* Register Form */}
      {canWrite && showRegisterForm && (
        <div className="mb-6 bg-surface-100 rounded-lg border border-primary-500/30 p-4">
          <h3 className="text-white font-medium text-sm mb-4">
            Register New Plugin
          </h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Name *
              </label>
              <input
                type="text"
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
                className={inputClass}
                placeholder="my-plugin"
              />
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Version *
              </label>
              <input
                type="text"
                value={form.version}
                onChange={(e) => setForm({ ...form, version: e.target.value })}
                className={inputClass}
                placeholder="1.0.0"
              />
            </div>
            <div className="col-span-2">
              <label className="block text-xs text-slate-400 mb-1">
                Description *
              </label>
              <input
                type="text"
                value={form.description}
                onChange={(e) =>
                  setForm({ ...form, description: e.target.value })
                }
                className={inputClass}
                placeholder="A brief description of the plugin"
              />
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Plugin Type
              </label>
              <select
                value={form.plugin_type}
                onChange={(e) =>
                  setForm({
                    ...form,
                    plugin_type: e.target.value as PluginType,
                  })
                }
                className={inputClass}
              >
                {PLUGIN_TYPES.map((t) => (
                  <option key={t} value={t}>
                    {t.replace(/_/g, " ")}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Capabilities (comma-separated)
              </label>
              <input
                type="text"
                value={capabilitiesInput}
                onChange={(e) => setCapabilitiesInput(e.target.value)}
                className={inputClass}
                placeholder="backup, restore, schedule"
              />
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Author
              </label>
              <input
                type="text"
                value={form.author ?? ""}
                onChange={(e) => setForm({ ...form, author: e.target.value })}
                className={inputClass}
                placeholder="Author name"
              />
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">
                Homepage
              </label>
              <input
                type="text"
                value={form.homepage ?? ""}
                onChange={(e) => setForm({ ...form, homepage: e.target.value })}
                className={inputClass}
                placeholder="https://example.com"
              />
            </div>
          </div>
          <div className="flex gap-2 mt-4">
            <button
              onClick={handleRegister}
              className="px-4 py-1.5 bg-primary-500 text-white text-sm rounded hover:bg-primary-600"
            >
              Register
            </button>
            <button
              onClick={() => setShowRegisterForm(false)}
              className="px-4 py-1.5 bg-surface-50 text-white text-sm rounded hover:bg-surface-100"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {/* Plugin Cards */}
      {plugins.length === 0 ? (
        <div className="text-center py-16">
          <Puzzle className="h-12 w-12 text-slate-600 mx-auto mb-4" />
          <p className="text-slate-400 text-sm">
            No plugins registered. Register your first plugin to extend Ragnarok.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-4">
          {plugins.map((plugin) => (
            <div
              key={plugin.id}
              className={`bg-surface-100 rounded-lg border p-4 ${
                plugin.status === "enabled"
                  ? "border-primary-700/20"
                  : "border-surface-50/50 opacity-60"
              }`}
            >
              <div className="flex items-start justify-between">
                <div className="flex items-center gap-3">
                  {getPluginTypeIcon(plugin.plugin_type)}
                  <div>
                    <h3 className="text-sm text-white font-medium">
                      {plugin.name}
                    </h3>
                    <span className="text-[10px] text-slate-600 font-mono">
                      v{plugin.version}
                    </span>
                  </div>
                </div>
                {canWrite && (
                  <div className="flex items-center gap-1">
                    <button
                      onClick={() => handleToggle(plugin)}
                      className={`p-1.5 rounded transition-colors ${
                        plugin.status === "enabled"
                          ? "text-success hover:bg-success/10"
                          : "text-slate-500 hover:bg-surface-50"
                      }`}
                      title={
                        plugin.status === "enabled" ? "Disable" : "Enable"
                      }
                    >
                      {plugin.status === "enabled" ? (
                        <Power className="h-3.5 w-3.5" />
                      ) : (
                        <PowerOff className="h-3.5 w-3.5" />
                      )}
                    </button>
                    <button
                      onClick={() => setDeleteTarget(plugin)}
                      className="p-1.5 text-slate-500 hover:text-danger hover:bg-danger/10 rounded transition-colors"
                      title="Unregister"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                )}
              </div>

              <p className="text-xs text-slate-400 mt-2">
                {plugin.description}
              </p>

              <div className="flex flex-wrap gap-1 mt-3">
                <span className="text-[10px] px-2 py-0.5 rounded-full bg-primary-700/20 text-primary-400 capitalize">
                  {plugin.plugin_type.replace(/_/g, " ")}
                </span>
                {plugin.capabilities.map((cap) => (
                  <span
                    key={cap}
                    className="text-[10px] px-2 py-0.5 rounded-full bg-surface-200 text-slate-400"
                  >
                    {cap}
                  </span>
                ))}
              </div>

              <div className="flex items-center justify-between mt-3 pt-3 border-t border-primary-700/10">
                <div className="text-[10px] text-slate-600">
                  {plugin.author && <span>by {plugin.author}</span>}
                </div>
                <div className="flex items-center gap-2">
                  <span
                    className={`text-[10px] flex items-center gap-1 ${
                      plugin.status === "enabled"
                        ? "text-success"
                        : plugin.status === "error"
                          ? "text-danger"
                          : "text-slate-500"
                    }`}
                  >
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${
                        plugin.status === "enabled"
                          ? "bg-success"
                          : plugin.status === "error"
                            ? "bg-danger"
                            : "bg-slate-500"
                      }`}
                    />
                    {plugin.status}
                  </span>
                  {plugin.homepage && (
                    <a
                      href={plugin.homepage}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-slate-500 hover:text-primary-400"
                    >
                      <ExternalLink className="h-3 w-3" />
                    </a>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Confirm Delete Dialog */}
      <ConfirmDialog
        open={deleteTarget !== null}
        title="Unregister Plugin"
        message={`Are you sure you want to unregister "${deleteTarget?.name}"? This action cannot be undone.`}
        confirmLabel="Unregister"
        onConfirm={handleDelete}
        onCancel={() => setDeleteTarget(null)}
        destructive
      />
    </div>
  );
}
