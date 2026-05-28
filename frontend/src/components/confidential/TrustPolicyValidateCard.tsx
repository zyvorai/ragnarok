// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { ShieldAlert } from "lucide-react";
import { validateTrustPolicy } from "@/services/api";
import type { TrustPolicyValidation } from "@/types";

const SAMPLE_POLICY = `{
  "require": ["confidential_compute", "attestation_required"]
}`;

export default function TrustPolicyValidateCard() {
  const [policy, setPolicy] = useState(SAMPLE_POLICY);
  const [result, setResult] = useState<TrustPolicyValidation | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await validateTrustPolicy({ policy });
      setResult(res);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Validation failed");
      setResult(null);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="card-surface p-4 space-y-3">
      <h3 className="text-sm font-semibold text-white flex items-center gap-2">
        <ShieldAlert className="h-4 w-4 text-amber-400" />
        Trust policy validate
      </h3>
      <p className="text-xs text-slate-500">
        Dry-run policy against a confidential VM stub before enabling enforcement.
      </p>
      <textarea
        value={policy}
        onChange={(e) => setPolicy(e.target.value)}
        rows={5}
        className="input-field text-xs font-mono"
        spellCheck={false}
      />
      <button
        type="button"
        onClick={() => void run()}
        disabled={loading}
        className="px-3 py-1.5 rounded-lg text-xs bg-amber-600/80 hover:bg-amber-600 text-white disabled:opacity-50"
      >
        {loading ? "Validating…" : "Validate policy"}
      </button>

      {error && (
        <p className="text-xs text-red-300 bg-red-500/10 border border-red-500/30 rounded px-2 py-1">
          {error}
        </p>
      )}

      {result && (
        <div
          className={`text-xs rounded border px-3 py-2 ${
            result.valid
              ? "border-emerald-700/30 bg-emerald-900/20 text-emerald-200"
              : "border-red-700/30 bg-red-900/20 text-red-200"
          }`}
        >
          <p className="font-medium mb-1">{result.valid ? "Policy valid" : "Policy violations"}</p>
          {result.violations.length > 0 ? (
            <ul className="list-disc list-inside space-y-0.5">
              {result.violations.map((v) => (
                <li key={v}>{v}</li>
              ))}
            </ul>
          ) : (
            <p>No violations against the sample confidential VM spec.</p>
          )}
        </div>
      )}
    </div>
  );
}
