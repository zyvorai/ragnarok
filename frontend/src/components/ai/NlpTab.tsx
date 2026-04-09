import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Sparkles } from "lucide-react";
import { createVm } from "@/services/api";
import type { NlpResponse } from "@/types";

interface NlpTabProps {
  nlpPrompt: string;
  setNlpPrompt: (v: string) => void;
  nlpResponse: NlpResponse | null;
  loading: boolean;
  onSubmit: (e: React.FormEvent) => void;
  onSuccess: (msg: string) => void;
  onError: (msg: string) => void;
}

export default function NlpTab({
  nlpPrompt,
  setNlpPrompt,
  nlpResponse,
  loading,
  onSubmit,
  onSuccess,
  onError,
}: NlpTabProps) {
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);

  const handleCreateVm = async () => {
    if (!nlpResponse?.parsed_request) return;
    const req = nlpResponse.parsed_request;

    setCreating(true);
    try {
      await createVm({
        name: req.name || "ai-generated-vm",
        cpu: req.cpu || 2,
        memory: req.memory || "4Gi",
        disk: "20Gi",
        image: req.image || "quay.io/containerdisks/ubuntu:22.04",
        namespace: "default",
        auto_start: true,
      });
      onSuccess(`VM "${req.name || "ai-generated-vm"}" created successfully`);
      navigate("/vms");
    } catch {
      onError("Failed to create VM from AI specification");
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
        Describe your VM requirements in plain English and let AI convert it to
        specifications.
      </p>

      <form onSubmit={onSubmit} className="mb-6">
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
            disabled={loading}
            className="px-6 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 disabled:opacity-50"
          >
            {loading ? "Processing..." : "Parse"}
          </button>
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
              <div className="bg-surface-50 rounded p-3 space-y-1">
                {nlpResponse.parsed_request.name && (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">Name:</span>{" "}
                    {nlpResponse.parsed_request.name}
                  </p>
                )}
                {nlpResponse.parsed_request.cpu && (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">CPU:</span>{" "}
                    {nlpResponse.parsed_request.cpu} cores
                  </p>
                )}
                {nlpResponse.parsed_request.memory && (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">Memory:</span>{" "}
                    {nlpResponse.parsed_request.memory}
                  </p>
                )}
                {nlpResponse.parsed_request.image && (
                  <p className="text-slate-300">
                    <span className="font-medium text-white">Image:</span>{" "}
                    {nlpResponse.parsed_request.image}
                  </p>
                )}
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
                onClick={handleCreateVm}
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
