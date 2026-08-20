// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { Brain, Plus, RefreshCw, Trash2, Zap } from "lucide-react";
import {
  createZyraProvider,
  deleteZyraProvider,
  getZyraRoutingRules,
  listZyraProviders,
  testZyraProvider,
} from "@/services/api";
import type { CreateZyraProviderRequest, RoutingRulePreview, ZyraProvider } from "@/types";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";

const PROVIDER_KINDS = [
  { value: "openai", label: "OpenAI" },
  { value: "anthropic", label: "Anthropic" },
  { value: "ollama", label: "Ollama (local)" },
  { value: "custom", label: "OpenAI-compatible" },
];

const DEFAULT_MODELS: Record<string, { modelName: string; displayName: string }[]> = {
  openai: [
    { modelName: "gpt-4o-mini", displayName: "GPT-4o Mini" },
    { modelName: "gpt-4o", displayName: "GPT-4o" },
  ],
  anthropic: [
    { modelName: "claude-3-5-sonnet-20241022", displayName: "Claude Sonnet" },
    { modelName: "claude-3-opus-20240229", displayName: "Claude Opus" },
  ],
  ollama: [{ modelName: "llama3.2", displayName: "Llama 3.2" }],
  custom: [{ modelName: "default", displayName: "Default model" }],
};

export default function AiProvidersPanel() {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [providers, setProviders] = useState<ZyraProvider[]>([]);
  const [rules, setRules] = useState<RoutingRulePreview[]>([]);
  const [loading, setLoading] = useState(true);
  const [showForm, setShowForm] = useState(false);
  const [testing, setTesting] = useState<string | null>(null);
  const [form, setForm] = useState<CreateZyraProviderRequest>({
    name: "",
    kind: "openai",
    endpoint: "",
    apiKey: "",
    enabled: true,
    models: [],
  });

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [p, r] = await Promise.all([listZyraProviders(), getZyraRoutingRules()]);
      setProviders(p);
      setRules(r);
    } catch {
      addToast("Failed to load AI providers", "error");
    } finally {
      setLoading(false);
    }
  }, [addToast]);

  useEffect(() => {
    void load();
  }, [load]);

  const onKindChange = (kind: string) => {
    const models = (DEFAULT_MODELS[kind] ?? []).map((m, i) => ({
      modelName: m.modelName,
      displayName: m.displayName,
      enabled: true,
      isDefault: i === 0,
      capabilities: kind === "ollama" ? ["fast"] : ["code"],
    }));
    setForm((f) => ({
      ...f,
      kind,
      endpoint:
        kind === "ollama"
          ? "http://localhost:11434/v1"
          : kind === "anthropic"
            ? "https://api.anthropic.com/v1"
            : kind === "openai"
              ? "https://api.openai.com/v1"
              : f.endpoint,
      models,
    }));
  };

  const handleCreate = async () => {
    if (!form.name.trim()) {
      addToast("Provider name is required", "error");
      return;
    }
    try {
      await createZyraProvider(form);
      addToast("AI provider added", "success");
      setShowForm(false);
      setForm({ name: "", kind: "openai", endpoint: "", apiKey: "", enabled: true, models: [] });
      void load();
    } catch {
      addToast("Failed to create provider", "error");
    }
  };

  const handleTest = async (id: string) => {
    setTesting(id);
    try {
      const health = await testZyraProvider(id);
      addToast(health.message, health.status === "healthy" ? "success" : "error");
      void load();
    } catch {
      addToast("Connection test failed", "error");
    } finally {
      setTesting(null);
    }
  };

  const handleDelete = async (id: string, name: string) => {
    if (!(await confirm(`Remove provider "${name}"?`, { destructive: true }))) return;
    try {
      await deleteZyraProvider(id);
      addToast("Provider removed", "success");
      void load();
    } catch {
      addToast("Failed to delete provider", "error");
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-2">
        <p className="text-xs text-slate-500">
          Configure LLM providers for Zyra. API keys are encrypted at rest and never shown in full.
        </p>
        <div className="flex gap-2">
          <button type="button" onClick={() => void load()} className="btn-secondary text-xs">
            <RefreshCw className="h-3.5 w-3.5" />
            Refresh
          </button>
          <button type="button" onClick={() => setShowForm(!showForm)} className="btn-primary text-xs">
            <Plus className="h-3.5 w-3.5" />
            Add provider
          </button>
        </div>
      </div>

      {showForm && (
        <div className="rounded-lg border border-primary-700/30 bg-[#0F1419] p-4 space-y-3">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <label className="block text-xs text-slate-400">
              Name
              <input
                className={INPUT_FIELD_CLASS + " mt-1 w-full text-sm"}
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
                placeholder="Production OpenAI"
              />
            </label>
            <label className="block text-xs text-slate-400">
              Kind
              <select
                className={INPUT_FIELD_CLASS + " mt-1 w-full text-sm"}
                value={form.kind}
                onChange={(e) => onKindChange(e.target.value)}
              >
                {PROVIDER_KINDS.map((k) => (
                  <option key={k.value} value={k.value}>
                    {k.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-xs text-slate-400 md:col-span-2">
              Endpoint URL
              <input
                className={INPUT_FIELD_CLASS + " mt-1 w-full text-sm font-mono"}
                value={form.endpoint ?? ""}
                onChange={(e) => setForm({ ...form, endpoint: e.target.value })}
              />
            </label>
            <label className="block text-xs text-slate-400 md:col-span-2">
              API Key
              <input
                type="password"
                className={INPUT_FIELD_CLASS + " mt-1 w-full text-sm font-mono"}
                value={form.apiKey ?? ""}
                onChange={(e) => setForm({ ...form, apiKey: e.target.value })}
                placeholder={form.kind === "ollama" ? "Optional for local Ollama" : "sk-..."}
              />
            </label>
          </div>
          <div className="flex gap-2">
            <button type="button" onClick={() => void handleCreate()} className="btn-primary text-sm">
              Save provider
            </button>
            <button type="button" onClick={() => setShowForm(false)} className="btn-secondary text-sm">
              Cancel
            </button>
          </div>
        </div>
      )}

      {loading ? (
        <p className="text-sm text-slate-500">Loading providers…</p>
      ) : providers.length === 0 ? (
        <p className="text-sm text-slate-500">
          No providers configured. Add OpenAI, Anthropic, or Ollama — or set OPENAI_API_KEY to auto-seed on boot.
        </p>
      ) : (
        <ul className="space-y-2">
          {providers.map((p) => (
            <li
              key={p.id}
              className="flex items-center justify-between gap-3 rounded-lg border border-primary-700/20 bg-[#0F1419] px-3 py-2"
            >
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <Brain className="h-4 w-4 text-primary-400 shrink-0" />
                  <span className="font-medium text-white text-sm">{p.name}</span>
                  <span className="text-[10px] uppercase px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-400">
                    {p.kind}
                  </span>
                  {p.health && (
                    <span
                      className={`text-[10px] px-1.5 py-0.5 rounded ${
                        p.health === "healthy"
                          ? "bg-success/20 text-success"
                          : "bg-danger/20 text-danger"
                      }`}
                    >
                      {p.health}
                    </span>
                  )}
                </div>
                <p className="text-xs text-slate-500 mt-0.5 truncate">
                  {p.endpoint ?? "default endpoint"}
                  {p.apiKeyMasked ? ` · ${p.apiKeyMasked}` : ""}
                </p>
              </div>
              <div className="flex gap-1 shrink-0">
                <button
                  type="button"
                  disabled={testing === p.id}
                  onClick={() => void handleTest(p.id)}
                  className="btn-secondary !px-2 !py-1 text-xs"
                >
                  <Zap className="h-3.5 w-3.5" />
                  {testing === p.id ? "…" : "Test"}
                </button>
                <button
                  type="button"
                  onClick={() => void handleDelete(p.id, p.name)}
                  className="btn-secondary !px-2 !py-1 text-xs text-danger"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      {rules.length > 0 && (
        <div className="mt-4">
          <h4 className="text-xs font-medium text-slate-400 uppercase tracking-wider mb-2">
            Auto routing preview
          </h4>
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="text-slate-500 border-b border-primary-700/20">
                  <th className="text-left py-2 pr-2">Task</th>
                  <th className="text-left py-2 pr-2">Agent</th>
                  <th className="text-left py-2">Preferred models</th>
                </tr>
              </thead>
              <tbody>
                {rules.map((r) => (
                  <tr key={r.task} className="border-b border-primary-700/10">
                    <td className="py-2 pr-2 text-slate-300">{r.task}</td>
                    <td className="py-2 pr-2 text-primary-300">{r.agent}</td>
                    <td className="py-2 text-slate-400">{r.preferredModels.join(", ")}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
      {confirmDialog}
    </div>
  );
}
