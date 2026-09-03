// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useState } from "react";
import { FileKey, Wand2 } from "lucide-react";
import { generateKataInitData, validateKataInitData } from "@/services/api";

const SAMPLE_REGO = `package agent

default allow = false

allow {
  input.confidential == true
  input.attestation.verified == true
}`;

export default function KataInitDataWizardCard() {
  const [policy, setPolicy] = useState(SAMPLE_REGO);
  const [workloadName, setWorkloadName] = useState("");
  const [vcpus, setVcpus] = useState("2");
  const [memoryMb, setMemoryMb] = useState("2048");
  const [result, setResult] = useState<{
    valid: boolean;
    violations: string[];
    annotations: Record<string, string>;
    policyHash: string;
    initDataPreview: string;
  } | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const body = () => ({
    policy,
    workloadName: workloadName.trim() || undefined,
    hypervisorVcpus: Number(vcpus) || undefined,
    hypervisorMemoryMb: Number(memoryMb) || undefined,
  });

  const dryRun = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await validateKataInitData(body());
      setResult(res);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Validation failed");
      setResult(null);
    } finally {
      setLoading(false);
    }
  };

  const generate = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await generateKataInitData(body());
      setResult(res);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Generate failed");
      setResult(null);
    } finally {
      setLoading(false);
    }
  };

  const workloadPayload = result?.valid
    ? JSON.stringify(
        {
          annotations: result.annotations,
          sandboxAnnotations: result.annotations,
        },
        null,
        2,
      )
    : "";

  return (
    <div className="card-surface p-4 space-y-3">
      <h3 className="text-sm font-semibold text-white flex items-center gap-2">
        <FileKey className="h-4 w-4 text-[var(--ed-violet)]" />
        Kata init-data & agent policy (K12)
      </h3>
      <p className="text-xs text-slate-500">
        Paste Rego or JSON policy → dry-run → apply annotation bundle to workload create payload.
      </p>
      <textarea
        value={policy}
        onChange={(e) => setPolicy(e.target.value)}
        rows={6}
        className="input-field text-xs font-mono w-full"
        spellCheck={false}
      />
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
        <input
          value={workloadName}
          onChange={(e) => setWorkloadName(e.target.value)}
          placeholder="workload name (optional)"
          className="input-field text-xs"
        />
        <input
          value={vcpus}
          onChange={(e) => setVcpus(e.target.value)}
          placeholder="vCPUs"
          type="number"
          min={1}
          className="input-field text-xs"
        />
        <input
          value={memoryMb}
          onChange={(e) => setMemoryMb(e.target.value)}
          placeholder="memory MiB"
          type="number"
          min={512}
          className="input-field text-xs"
        />
      </div>
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => void dryRun()}
          disabled={loading}
          className="px-3 py-1.5 rounded-lg text-xs bg-slate-700 text-white disabled:opacity-50"
        >
          Dry-run validate
        </button>
        <button
          type="button"
          onClick={() => void generate()}
          disabled={loading}
          className="px-3 py-1.5 rounded-lg text-xs text-white disabled:opacity-50 flex items-center gap-1"
          style={{ background: "var(--ed-violet)" }}
        >
          <Wand2 className="h-3 w-3" />
          Generate bundle
        </button>
      </div>

      {error && (
        <p
          className="text-xs rounded px-2 py-1"
          style={{
            color: "var(--ed-danger)",
            background: "color-mix(in srgb, var(--ed-danger) 10%, transparent)",
            border: "1px solid color-mix(in srgb, var(--ed-danger) 30%, transparent)",
          }}
        >
          {error}
        </p>
      )}

      {result && (
        <div
          className="text-xs rounded border px-3 py-2 space-y-2"
          style={
            result.valid
              ? {
                  borderColor: "color-mix(in srgb, var(--ed-success) 30%, transparent)",
                  background: "color-mix(in srgb, var(--ed-success) 12%, transparent)",
                  color: "var(--ed-success)",
                }
              : {
                  borderColor: "color-mix(in srgb, var(--ed-danger) 30%, transparent)",
                  background: "color-mix(in srgb, var(--ed-danger) 12%, transparent)",
                  color: "var(--ed-danger)",
                }
          }
        >
          <p className="font-medium">{result.valid ? "Policy valid" : "Policy violations"}</p>
          {result.violations.length > 0 && (
            <ul className="list-disc list-inside">
              {result.violations.map((v) => (
                <li key={v}>{v}</li>
              ))}
            </ul>
          )}
          {result.valid && (
            <>
              <p className="text-slate-400">Policy hash: {result.policyHash}</p>
              <pre className="text-[10px] overflow-auto max-h-32 bg-black/20 p-2 rounded">
                {workloadPayload}
              </pre>
            </>
          )}
        </div>
      )}
    </div>
  );
}
