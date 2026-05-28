// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Shield, ShieldAlert, KeyRound } from "lucide-react";
import {
  explainAttestation,
  getAttestationStatus,
  getConfidentialCapabilities,
  getConfidentialTrustScore,
  getSecretStatus,
  postTrustEvaluate,
  postTrustEnforce,
} from "@/services/api";
import type {
  AttestationStatus,
  AttestGatedSecretStatus,
  ExplainReport,
  NetworkTrustScore,
  TrustEvaluateResult,
  TrustEnforceResult,
} from "@/types";

function TrustBar({ label, value }: { label: string; value: number }) {
  const pct = Math.round(value * 100);
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs text-slate-400">
        <span>{label}</span>
        <span>{pct}%</span>
      </div>
      <div className="h-1.5 rounded-full bg-slate-700/50 overflow-hidden">
        <div
          className={`h-full rounded-full ${
            pct >= 80 ? "bg-emerald-500" : pct >= 50 ? "bg-amber-500" : "bg-red-500"
          }`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}

interface Props {
  vmName: string;
  vmId: string;
}

export default function ConfidentialAttestationCard({ vmName, vmId }: Props) {
  const [status, setStatus] = useState<AttestationStatus | null>(null);
  const [trust, setTrust] = useState<NetworkTrustScore | null>(null);
  const [secrets, setSecrets] = useState<AttestGatedSecretStatus[]>([]);
  const [explain, setExplain] = useState<ExplainReport | null>(null);
  const [showExplain, setShowExplain] = useState(false);
  const [trustEval, setTrustEval] = useState<TrustEvaluateResult | TrustEnforceResult | null>(
    null,
  );
  const [loading, setLoading] = useState(true);
  const [attestationMode, setAttestationMode] = useState<string | null>(null);

  useEffect(() => {
    void getConfidentialCapabilities()
      .then((c) => setAttestationMode(c.attestationMode ?? null))
      .catch(() => setAttestationMode(null));
  }, []);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      setLoading(true);
      try {
        const [st, tr, sec] = await Promise.all([
          getAttestationStatus(vmName).catch(() => null),
          getConfidentialTrustScore(vmId).catch(() => null),
          getSecretStatus(vmName).catch(() => []),
        ]);
        if (!cancelled) {
          setStatus(st);
          setTrust(tr);
          setSecrets(sec);
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [vmName, vmId]);

  const loadExplain = async () => {
    if (explain) {
      setShowExplain((v) => !v);
      return;
    }
    const ex = await explainAttestation(vmName);
    setExplain(ex);
    setShowExplain(true);
  };

  const loadTrustEval = async () => {
    const r = await postTrustEvaluate({ vm_id: vmName });
    setTrustEval(r);
  };

  const enforceTrust = async () => {
    const r = await postTrustEnforce({ vm_id: vmName });
    setTrustEval(r);
  };

  if (loading) {
    return (
      <div className="text-sm text-slate-400 animate-pulse">Loading attestation…</div>
    );
  }

  const passed = status?.last_verdict === "pass";

  return (
    <div className="rounded-lg card-surface border-amber-500/25 p-4 space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold text-amber-200 flex items-center gap-2">
          {attestationMode && (
            <span className="text-[10px] font-normal uppercase tracking-wide px-1.5 py-0.5 rounded bg-slate-800/60 text-slate-400 border border-slate-700/40">
              {attestationMode}
            </span>
          )}
          {passed ? (
            <Shield className="h-4 w-4 text-emerald-400" />
          ) : (
            <ShieldAlert className="h-4 w-4 text-amber-400" />
          )}
          Confidential attestation
        </h3>
        {trust && (
          <span
            className={`text-xs px-2 py-0.5 rounded ${
              trust.composite >= 0.8
                ? "bg-emerald-500/20 text-emerald-300"
                : trust.composite >= 0.5
                  ? "bg-amber-500/20 text-amber-300"
                  : "bg-red-500/20 text-red-300"
            }`}
          >
            {Math.round(trust.composite * 100)}% trust
          </span>
        )}
      </div>

      {trust && (
        <div className="space-y-2">
          <TrustBar label="Attestation" value={trust.attestation_score} />
          <TrustBar label="Network policy" value={trust.network_policy_score} />
          <TrustBar label="Firmware exposure" value={trust.firmware_exposure_score} />
          {trust.side_channel_score != null && (
            <TrustBar label="Side-channel defense" value={trust.side_channel_score} />
          )}
          {trust.side_channel_summary && (
            <p className="text-[11px] text-slate-500">{trust.side_channel_summary}</p>
          )}
          {trust.spiffe_id && (
            <p className="text-[11px] text-slate-500 font-mono truncate" title={trust.spiffe_id}>
              SPIFFE identity: {trust.spiffe_id}
            </p>
          )}
        </div>
      )}

      {status ? (
        <p className="text-sm text-slate-300">
          Last verdict:{" "}
          <span className={passed ? "text-emerald-400" : "text-amber-400"}>
            {status.last_verdict}
          </span>
          {status.drift && (
            <span className="ml-2 text-rose-400">(measurement drift)</span>
          )}
        </p>
      ) : (
        <p className="text-sm text-slate-500">No attestation report yet for this VM.</p>
      )}

      {secrets.length > 0 && (
        <div className="border-t border-primary-700/20 pt-3 space-y-2">
          <h4 className="text-xs font-medium text-slate-400 flex items-center gap-1">
            <KeyRound className="h-3.5 w-3.5" />
            Attest-gated secrets
          </h4>
          <ul className="text-xs space-y-1">
            {secrets.map((s) => (
              <li key={s.secret_name} className="flex justify-between text-slate-400">
                <span>{s.secret_name}</span>
                <span className={s.state === "released" ? "text-emerald-400" : "text-amber-400"}>
                  {s.state}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="flex flex-wrap gap-3">
        <button
          type="button"
          onClick={() => void loadExplain()}
          className="text-xs text-primary-400 hover:text-primary-300"
        >
          {showExplain ? "Hide" : "Explain"} measurements / failure reasons
        </button>
        <button
          type="button"
          onClick={() => void loadTrustEval()}
          className="text-xs text-violet-400 hover:text-violet-300"
        >
          Evaluate trust
        </button>
        <button
          type="button"
          onClick={() => void enforceTrust()}
          className="text-xs text-red-400 hover:text-red-300"
        >
          Enforce quarantine/revoke
        </button>
      </div>
      {trustEval && (
        <div className="text-xs border-t border-primary-700/20 pt-2 space-y-1">
          <p className="text-slate-300">
            {"message" in trustEval ? trustEval.message : trustEval.summary}
          </p>
          {"enforced" in trustEval && trustEval.enforced && (
            <p className="text-red-300">
              Enforced — {trustEval.secrets_revoked} secret(s) revoked
            </p>
          )}
          {"action" in trustEval && !("enforced" in trustEval) && (
            <p className="text-slate-500">
              Action: <span className="text-amber-300">{trustEval.action}</span> ·{" "}
              {trustEval.label}
            </p>
          )}
        </div>
      )}
      {showExplain && explain && (
        <div className="text-xs text-slate-400 border-t border-primary-700/20 pt-2">
          <p className="text-slate-300 mb-1">{explain.summary}</p>
          {explain.failure_reasons.map((r) => (
            <p key={r.code}>
              {r.code}: {r.message}
            </p>
          ))}
        </div>
      )}
    </div>
  );
}
