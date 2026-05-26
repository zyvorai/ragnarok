// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Sparkles } from "lucide-react";
import api from "@/services/api";
import { createVm } from "@/services/api";
import type { CreateVmRequest, NlpResponse } from "@/types";

function parseSshLines(raw: string): string[] | undefined {
  const lines = raw
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  return lines.length ? lines : undefined;
}

interface NlpTabProps {
  nlpPrompt: string;
  setNlpPrompt: (v: string) => void;
  nlpResponse: NlpResponse | null;
  setNlpResponse: (v: NlpResponse | null) => void;
  nlpLoading: boolean;
  setNlpLoading: (v: boolean) => void;
  setError: (v: string | null) => void;
  onSuccess: (msg: string) => void;
}

export default function NlpTab({
  nlpPrompt,
  setNlpPrompt,
  nlpResponse,
  setNlpResponse,
  nlpLoading,
  setNlpLoading,
  setError,
  onSuccess,
}: NlpTabProps) {
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);
  const [addParseKeys, setAddParseKeys] = useState(false);
  const [parseSshText, setParseSshText] = useState("");
  const [parseRootPassword, setParseRootPassword] = useState("");
  const [parseUseSecret, setParseUseSecret] = useState(true);

  const handleParse = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!nlpPrompt.trim()) return;
    setNlpLoading(true);
    setError(null);
    try {
      const ssh_keys =
        addParseKeys && parseSshText.trim() ? parseSshLines(parseSshText) : undefined;
      const response = await api.post<NlpResponse>("/ai/nlp/parse", {
        prompt: nlpPrompt,
        ...(ssh_keys?.length ? { ssh_keys } : {}),
        ...(parseRootPassword.trim()
          ? { initial_root_password: parseRootPassword.trim() }
          : {}),
        cloud_init_use_secret: parseUseSecret,
      });
      setNlpResponse(response.data);
    } catch {
      setError("Failed to parse NLP request");
    } finally {
      setNlpLoading(false);
    }
  };

  const handleCreateVm = async () => {
    if (!nlpResponse?.parsed_request) return;
    const req = nlpResponse.parsed_request;

    setCreating(true);
    try {
      await createVm({
        name: req.name || "ai-generated-vm",
        cpu: req.cpu || 2,
        memory: req.memory || "4Gi",
        disk: req.disk || "20Gi",
        image: req.image || "quay.io/containerdisks/ubuntu:22.04",
        namespace: req.namespace || "default",
        network: req.network,
        auto_start: req.auto_start ?? true,
        ...(req.source_type
          ? { source_type: req.source_type as CreateVmRequest["source_type"] }
          : {}),
        ...(req.pvc_name ? { pvc_name: req.pvc_name } : {}),
        ...(req.datavolume_name ? { datavolume_name: req.datavolume_name } : {}),
        ...(req.source_url ? { source_url: req.source_url } : {}),
        ...(req.ssh_keys?.length ? { ssh_keys: req.ssh_keys } : {}),
        ...(req.initial_root_password?.trim()
          ? { initial_root_password: req.initial_root_password.trim() }
          : {}),
        ...(req.cloud_init_use_secret !== undefined && req.cloud_init_use_secret !== null
          ? { cloud_init_use_secret: req.cloud_init_use_secret }
          : {}),
        ...(req.template_id ? { template_id: req.template_id } : {}),
        ...(req.labels ? { labels: req.labels as Record<string, unknown> } : {}),
      });
      onSuccess(`VM "${req.name || "ai-generated-vm"}" created successfully`);
      navigate("/vms");
    } catch {
      setError("Failed to create VM from AI specification");
    } finally {
      setCreating(false);
    }
  };

  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">
        Natural Language VM Provisioning
      </h2>
      <p className="text-slate-400 mb-6">
        Describe your VM requirements in plain English and let AI convert it to specifications.
      </p>

      <form onSubmit={handleParse} className="mb-6 space-y-4">
        <label htmlFor="nlp-prompt" className="block text-sm font-medium text-slate-300 mb-2">
          What kind of VM do you need?
        </label>
        <div className="flex gap-3">
          <input
            id="nlp-prompt"
            type="text"
            value={nlpPrompt}
            onChange={(e) => setNlpPrompt(e.target.value)}
            placeholder='Try: "Create an Ubuntu 22.04 VM with 8GB RAM and 4 cores named web-server"'
            className="flex-1 px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white placeholder-slate-400 focus:ring-2 focus:ring-primary-500/50 focus:border-transparent focus:outline-none"
          />
          <button
            type="submit"
            disabled={nlpLoading}
            className="px-6 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 disabled:opacity-50"
          >
            {nlpLoading ? "Processing..." : "Parse"}
          </button>
        </div>

        <div className="rounded-lg border border-primary-700/20 bg-surface-50/40 p-4 space-y-3">
          <p className="text-xs font-medium text-slate-300">Optional provisioning (merged into parse + create)</p>
          <div className="flex items-start gap-2">
            <input
              type="checkbox"
              id="nlp-parse-keys"
              checked={addParseKeys}
              onChange={(e) => setAddParseKeys(e.target.checked)}
              className="mt-0.5"
            />
            <label htmlFor="nlp-parse-keys" className="text-xs text-slate-400 cursor-pointer">
              Add SSH public keys (one per line)
            </label>
          </div>
          {addParseKeys && (
            <textarea
              rows={3}
              value={parseSshText}
              onChange={(e) => setParseSshText(e.target.value)}
              className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white font-mono text-xs"
              placeholder="ssh-ed25519 AAAA..."
            />
          )}
          <div>
            <label htmlFor="nlp-root-pw" className="block text-xs text-slate-500 mb-1">
              Root password override (optional)
            </label>
            <input
              id="nlp-root-pw"
              type="password"
              autoComplete="new-password"
              value={parseRootPassword}
              onChange={(e) => setParseRootPassword(e.target.value)}
              className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white text-sm"
              placeholder="Leave empty for server default"
            />
          </div>
          <label className="flex items-center gap-2 text-xs text-slate-400 cursor-pointer">
            <input
              type="checkbox"
              checked={parseUseSecret}
              onChange={(e) => setParseUseSecret(e.target.checked)}
            />
            Store cloud-init in Kubernetes Secret (recommended)
          </label>
        </div>
      </form>

      {nlpResponse && (
        <div className="border border-primary-500/50 rounded-lg p-6 bg-primary-500/10">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-bold text-lg text-white">AI Understanding</h3>
            <span className="px-3 py-1 bg-primary-500 text-white text-sm rounded-full">
              {nlpResponse.confidence.toFixed(0)}% confidence
            </span>
          </div>

          <div className="space-y-4">
            <div>
              <p className="text-sm font-medium text-slate-300 mb-1">Intent:</p>
              <p className="text-white">{nlpResponse.understood_intent}</p>
            </div>

            <div>
              <p className="text-sm font-medium text-slate-300 mb-1">
                Parsed Specifications:
              </p>
              <div className="bg-surface-50 rounded p-3 space-y-1 text-sm">
                <p className="text-slate-300">
                  <span className="font-medium text-white">Name:</span>{" "}
                  {nlpResponse.parsed_request.name}
                </p>
                <p className="text-slate-300">
                  <span className="font-medium text-white">CPU:</span>{" "}
                  {nlpResponse.parsed_request.cpu} cores
                </p>
                <p className="text-slate-300">
                  <span className="font-medium text-white">Memory:</span>{" "}
                  {nlpResponse.parsed_request.memory}
                </p>
                <p className="text-slate-300">
                  <span className="font-medium text-white">Disk:</span>{" "}
                  {nlpResponse.parsed_request.disk}
                </p>
                <p className="text-slate-300">
                  <span className="font-medium text-white">Image:</span>{" "}
                  {nlpResponse.parsed_request.image}
                </p>
                {nlpResponse.parsed_request.ssh_keys?.length ? (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">SSH keys:</span>{" "}
                    {nlpResponse.parsed_request.ssh_keys.length} key(s)
                  </p>
                ) : null}
                {nlpResponse.parsed_request.initial_root_password ? (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">Root password:</span> custom
                  </p>
                ) : null}
              </div>
            </div>

            {nlpResponse.warnings.length > 0 && (
              <div>
                <p className="text-sm font-medium text-warning mb-1">
                  Warnings:
                </p>
                <ul className="list-disc list-inside text-slate-300">
                  {nlpResponse.warnings.map((warning) => (
                    <li key={warning}>{warning}</li>
                  ))}
                </ul>
              </div>
            )}

            <div>
              <p className="text-sm font-medium text-slate-300 mb-1">
                Suggested Command:
              </p>
              <code className="block bg-surface-300 text-success p-3 rounded text-sm overflow-x-auto">
                {nlpResponse.suggested_command}
              </code>
            </div>

            {nlpResponse.understood_intent.includes("Create") && (
              <button
                type="button"
                onClick={() => void handleCreateVm()}
                disabled={creating}
                className="flex items-center gap-2 px-6 py-2 bg-success text-white rounded-lg hover:bg-success/80 disabled:opacity-50 font-medium"
              >
                <Sparkles className="h-4 w-4" />
                {creating ? "Creating VM..." : "Create VM from AI Spec"}
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
