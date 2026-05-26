import { useEffect, useState } from "react";
import { Shield, ShieldAlert } from "lucide-react";
import {
  explainAttestation,
  getAttestationStatus,
  getConfidentialTrustScore,
} from "@/services/api";
import type { AttestationStatus, ExplainReport, NetworkTrustScore } from "@/types";

interface Props {
  vmName: string;
  vmId: string;
}

export default function ConfidentialAttestationCard({ vmName, vmId }: Props) {
  const [status, setStatus] = useState<AttestationStatus | null>(null);
  const [trust, setTrust] = useState<NetworkTrustScore | null>(null);
  const [explain, setExplain] = useState<ExplainReport | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      setLoading(true);
      try {
        const [st, tr] = await Promise.all([
          getAttestationStatus(vmName).catch(() => null),
          getConfidentialTrustScore(vmId).catch(() => null),
        ]);
        if (!cancelled) {
          setStatus(st);
          setTrust(tr);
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
    const ex = await explainAttestation(vmName);
    setExplain(ex);
  };

  if (loading) {
    return (
      <div className="text-sm text-slate-400 animate-pulse">Loading attestation…</div>
    );
  }

  const passed = status?.last_verdict === "pass";

  return (
    <div className="rounded-lg border border-amber-500/25 bg-surface-100 p-4 space-y-3">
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
          <span className="text-xs text-slate-400">
            Trust score: {(trust.composite * 100).toFixed(0)}%
          </span>
        )}
      </div>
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
      <button
        type="button"
        onClick={() => void loadExplain()}
        className="text-xs text-primary-400 hover:text-primary-300"
      >
        Explain failure / measurements
      </button>
      {explain && (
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
