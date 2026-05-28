// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Lock, ShieldCheck } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";
import {
  getConfidentialCapabilities,
  getConfidentialImages,
  getConfidentialTrustScoresFleet,
  getFabricReadiness,
  getPlatformSummary,
  getRuntimePools,
  getSovereignStatus,
} from "@/services/api";
import PlatformSummaryCard from "@/components/confidential/PlatformSummaryCard";
import TrustPolicyValidateCard from "@/components/confidential/TrustPolicyValidateCard";
import FabricReadinessPanel from "@/components/confidential/FabricReadinessPanel";
import RuntimePoolsCard from "@/components/confidential/RuntimePoolsCard";
import RuntimePoolAdminCard from "@/components/confidential/RuntimePoolAdminCard";
import EnforcementModePanel from "@/components/confidential/EnforcementModePanel";
import FirmwareInventoryCard from "@/components/confidential/FirmwareInventoryCard";
import AiGpuPoolCard from "@/components/confidential/AiGpuPoolCard";
import KataWorkloadCard from "@/components/confidential/KataWorkloadCard";
import KataInitDataWizardCard from "@/components/confidential/KataInitDataWizardCard";
import KataInventoryCard from "@/components/confidential/KataInventoryCard";
import FabricCapabilitiesCard from "@/components/confidential/FabricCapabilitiesCard";
import MonitoringDashboardsCard from "@/components/confidential/MonitoringDashboardsCard";
import ConfidentialGovernanceCard from "@/components/confidential/ConfidentialGovernanceCard";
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
  const [platformSummary, setPlatformSummary] = useState<import("@/types").PlatformSummary | null>(null);
  const [search, setSearch] = useState("");
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [c, f, s, i, p, r, ps] = await Promise.all([
        getConfidentialCapabilities(),
        getConfidentialTrustScoresFleet().catch(() => []),
        getSovereignStatus().catch(() => null),
        getConfidentialImages().catch(() => []),
        getRuntimePools().catch(() => []),
        getFabricReadiness().catch(() => null),
        getPlatformSummary().catch(() => null),
      ]);
      setCaps(c);
      setFleet(f);
      setSovereign(s);
      setImages(i);
      setPools(p);
      setReadiness(r);
      setPlatformSummary(ps);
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
      <PageHeader
        title="Confidential computing"
        subtitle="Fleet TEE inventory, trust scores, and sovereign status — backed by Ragnarok attestation APIs."
        icon={<Lock className="h-7 w-7 text-amber-400" />}
        onRefresh={load}
        refreshing={loading}
      />

      <CompositeModeBanner className="mb-6" />

      <div className="mb-6">
        <PlatformSummaryCard summary={platformSummary} loading={loading} />
      </div>

      <div className="flex flex-wrap gap-3 mb-6">
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Filter confidential workloads…"
          className={`${INPUT_FIELD_CLASS} flex-1 min-w-[12rem] text-sm`}
        />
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
        <KataInventoryCard />
        <KataWorkloadCard />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <AiGpuPoolCard pools={pools} />
        <ConfidentialGovernanceCard />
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
        <TrustPolicyValidateCard />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <KataInitDataWizardCard />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <RuntimePoolAdminCard pools={pools} onChanged={() => void load()} />
        <FirmwareInventoryCard />
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
        <SpireStatusCard />
        <QuarantineFleetCard />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <MonitoringDashboardsCard embedGrafana={false} />
        <FabricCapabilitiesCard />
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-2 gap-6">
        <div className="card-surface p-4">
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

        <div className="card-surface p-4">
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
