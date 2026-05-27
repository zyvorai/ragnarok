// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Lock, RefreshCw, ShieldCheck } from "lucide-react";
import {
  getConfidentialCapabilities,
  getConfidentialImages,
  getConfidentialTrustScoresFleet,
  getFabricReadiness,
  getRuntimePools,
  getSovereignStatus,
} from "@/services/api";
import FabricReadinessPanel from "@/components/confidential/FabricReadinessPanel";
import RuntimePoolsCard from "@/components/confidential/RuntimePoolsCard";
import RuntimePoolAdminCard from "@/components/confidential/RuntimePoolAdminCard";
import EnforcementModePanel from "@/components/confidential/EnforcementModePanel";
import FirmwareInventoryCard from "@/components/confidential/FirmwareInventoryCard";
import AiGpuPoolCard from "@/components/confidential/AiGpuPoolCard";
import KataWorkloadCard from "@/components/confidential/KataWorkloadCard";
import Phase3PreviewCard from "@/components/confidential/Phase3PreviewCard";
import SpireStatusCard from "@/components/confidential/SpireStatusCard";
import QuarantineFleetCard from "@/components/confidential/QuarantineFleetCard";
import CompositeModeBanner from "@/components/confidential/CompositeModeBanner";
import TeeInventoryCard from "@/components/confidential/TeeInventoryCard";
import SovereignStatusCard from "@/components/confidential/SovereignStatusCard";
import FleetTrustTable from "@/components/confidential/FleetTrustTable";
import type { MeasuredImageManifest, NetworkTrustScore, SovereignConfig, TeeCapabilities } from "@/types";

export default function ConfidentialHub() {
  const [loading, setLoading] = useState(true);
  const [caps, setCaps] = useState<TeeCapabilities | null>(null);
  const [fleet, setFleet] = useState<NetworkTrustScore[]>([]);
  const [sovereign, setSovereign] = useState<SovereignConfig | null>(null);
  const [images, setImages] = useState<MeasuredImageManifest[]>([]);
  const [pools, setPools] = useState<import("@/types").RuntimePoolEntry[]>([]);
  const [readiness, setReadiness] = useState<import("@/types").FabricReadiness | null>(null);
  const [search, setSearch] = useState("");
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [c, f, s, i, p, r] = await Promise.all([
        getConfidentialCapabilities(),
        getConfidentialTrustScoresFleet().catch(() => []),
        getSovereignStatus().catch(() => null),
        getConfidentialImages().catch(() => []),
        getRuntimePools().catch(() => []),
        getFabricReadiness().catch(() => null),
      ]);
      setCaps(c);
      setFleet(f);
      setSovereign(s);
      setImages(i);
      setPools(p);
      setReadiness(r);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load confidential APIs");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  return (
    <div>
      <div className="mb-6">
        <h1 className="text-2xl font-bold text-white flex items-center gap-2">
          <Lock className="h-7 w-7 text-amber-400" />
          Confidential computing
        </h1>
        <p className="text-slate-400 text-sm mt-1">
          Fleet TEE inventory, trust scores, and sovereign status — backed by Ragnarok attestation APIs.
        </p>
      </div>

      <CompositeModeBanner className="mb-6" />

      <div className="flex flex-wrap gap-3 mb-6">
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Filter confidential workloads…"
          className="flex-1 min-w-[12rem] px-3 py-2 bg-surface-100 border border-primary-700/25 rounded-lg text-sm text-white"
        />
        <button
          type="button"
          onClick={() => void load()}
          disabled={loading}
          className="inline-flex items-center gap-2 px-3 py-2 rounded-lg bg-surface-100 border border-primary-700/25 text-sm text-slate-300 hover:text-white"
        >
          <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
          Refresh
        </button>
      </div>

      {error && (
        <div className="mb-6 text-sm text-red-300 bg-red-500/10 border border-red-500/30 rounded-lg px-4 py-3">
          {error}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4 mb-6">
        <div className="lg:col-span-2">
          <SovereignStatusCard sovereign={sovereign} />
        </div>
        <TeeInventoryCard caps={caps} />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <AiGpuPoolCard pools={pools} />
        <KataWorkloadCard />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <FabricReadinessPanel readiness={readiness} />
        <RuntimePoolsCard pools={pools} loading={loading} />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <EnforcementModePanel
          attestationMode={caps?.attestationMode}
          schedulerWebhook={caps?.schedulerWebhook}
        />
        <RuntimePoolAdminCard pools={pools} onChanged={() => void load()} />
      </div>

      <div className="mb-6">
        <FirmwareInventoryCard />
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
        <SpireStatusCard />
        <QuarantineFleetCard />
      </div>

      <div className="mb-6">
        <Phase3PreviewCard />
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-2 gap-6">
        <div className="rounded-lg border border-primary-700/25 bg-surface-100 p-4">
          <h2 className="text-lg font-semibold text-white mb-1 flex items-center gap-2">
            <ShieldCheck className="h-5 w-5 text-emerald-400" />
            Fleet trust scores
          </h2>
          <p className="text-sm text-slate-500 mb-4">
            Confidential VMs with attestation and policy signals
          </p>
          {loading && !fleet.length ? (
            <p className="text-sm text-slate-400 animate-pulse">Loading…</p>
          ) : (
            <FleetTrustTable scores={fleet} search={search} />
          )}
        </div>

        <div className="rounded-lg border border-primary-700/25 bg-surface-100 p-4">
          <h2 className="text-lg font-semibold text-white mb-1">Measured images</h2>
          <p className="text-sm text-slate-500 mb-4">Signed launch digests in the image catalog</p>
          {images.length === 0 ? (
            <p className="text-sm text-slate-500">No measured images registered yet.</p>
          ) : (
            <div className="overflow-auto max-h-[28rem]">
              <table className="w-full text-sm">
                <thead>
                  <tr className="text-left text-slate-500 border-b border-primary-700/20">
                    <th className="pb-2 pr-3">Name</th>
                    <th className="pb-2 pr-3">Launch digest</th>
                    <th className="pb-2">Signed</th>
                  </tr>
                </thead>
                <tbody>
                  {images.map((img) => (
                    <tr key={img.name} className="border-b border-primary-700/10">
                      <td className="py-2 pr-3 text-slate-200">{img.name}</td>
                      <td className="py-2 pr-3 font-mono text-xs text-slate-400 truncate max-w-[12rem]">
                        {img.launch_digest ?? img.image_hash}
                      </td>
                      <td className="py-2 text-slate-500 text-xs">{img.signed_at}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
