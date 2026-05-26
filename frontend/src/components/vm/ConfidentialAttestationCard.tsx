import { useEffect, useState } from "react";
import { Shield, ShieldAlert, KeyRound } from "lucide-react";
import {
  explainAttestation,
  getAttestationStatus,
  getConfidentialTrustScore,
  getSecretStatus,
} from "@/services/api";
import type {
  AttestationStatus,
  AttestGatedSecretStatus,
  ExplainReport,
  NetworkTrustScore,
} from "@/types";

function TrustBar({ label, value }: { label: string; value: number }) {
  const pct = Math.round(value * 100);
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs text-slate-400">
        <span>{label}</span>
        <span>{pct}%</span>
      </div>
      <div className="h-1.5 rounded-full bg-surface-50 overflow-hidden">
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
  const [loading, setLoading] = useState(true);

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

  if (loading) {
    return (
      <div className="text-sm text-slate-400 animate-pulse">Loading attestation…</div>
    );
  }

  const passed = status?.last_verdict === "pass";

  return (
    <div className="rounded-lg border border-amber-500/25 bg-surface-100 p-4 space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold text-amber-200 flex items-center gap-2">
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

      <button
        type="button"
        onClick={() => void loadExplain()}
        className="text-xs text-primary-400 hover:text-primary-300"
      >
        {showExplain ? "Hide" : "Explain"} measurements / failure reasons
      </button>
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
