// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getSovereignV3Peers,
  getSovereignV3Readiness,
  getSovereignV3Snapshot,
  registerSovereignV3Peer,
} from "@/services/api";

type FederationPeer = {
  id: string;
  name: string;
  region: string;
  trustDomain: string;
  attestationPolicy: string;
  status: string;
};

export default function SovereignCloudV3Card() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [peers, setPeers] = useState<FederationPeer[]>([]);
  const [readiness, setReadiness] = useState<Record<string, unknown> | null>(null);
  const [name, setName] = useState("Partner-Cloud-1");
  const [region, setRegion] = useState("eu-central-1");
  const [trustDomain, setTrustDomain] = useState("partner.example.dev");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getSovereignV3Snapshot().then(setSnapshot).catch(() => null),
      getSovereignV3Peers()
        .then((rows) => setPeers(rows as unknown as FederationPeer[]))
        .catch(() => setPeers([])),
      getSovereignV3Readiness().then(setReadiness).catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const register = async () => {
    setStatus(null);
    try {
      await registerSovereignV3Peer({ name, region, trustDomain });
      setStatus("Peer registered");
      refresh();
    } catch {
      setStatus("Registration failed");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div>
        <h3 className="text-lg font-semibold text-white">Sovereign cloud v3 (phases 711–720)</h3>
        <p className="text-sm text-slate-400">Confidential federation — SPIRE, runtime pools, peers</p>
      </div>
      {snapshot && (
        <div className="grid grid-cols-3 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Peers</div>
            <div className="text-white">{String(snapshot.peers ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Pools</div>
            <div className="text-white">{String(snapshot.runtimePools ?? 0)}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">SPIRE</div>
            <div className="text-emerald-300">
              {snapshot.spire && typeof snapshot.spire === "object" && "federationReady" in (snapshot.spire as object)
                ? String((snapshot.spire as { federationReady?: boolean }).federationReady)
                : "—"}
            </div>
          </div>
        </div>
      )}
      {readiness && (
        <pre className="text-xs text-slate-300 overflow-x-auto bg-slate-950/80 p-3 rounded-lg">
          {JSON.stringify(readiness, null, 2)}
        </pre>
      )}
      <div className="grid md:grid-cols-2 gap-4">
        <div className="space-y-2 max-h-48 overflow-y-auto">
          {peers.map((p) => (
            <div key={p.id} className="rounded-lg bg-slate-950/80 p-3 text-sm">
              <div className="text-white font-medium">{p.name}</div>
              <div className="text-slate-500 text-xs">{p.region} · {p.trustDomain} · {p.status}</div>
            </div>
          ))}
        </div>
        <div className="space-y-2">
          <input value={name} onChange={(e) => setName(e.target.value)} className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white" />
          <input value={region} onChange={(e) => setRegion(e.target.value)} className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white" />
          <input value={trustDomain} onChange={(e) => setTrustDomain(e.target.value)} className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white" />
          <button type="button" onClick={() => void register()} className="px-3 py-2 text-sm rounded-lg bg-teal-700 text-white hover:bg-teal-600">
            Register peer
          </button>
          {status && <p className="text-xs text-slate-400">{status}</p>}
        </div>
      </div>
    </div>
  );
}
