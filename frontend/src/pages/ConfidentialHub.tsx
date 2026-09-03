// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { Activity, AlertTriangle, Image, Lock, Server, ShieldCheck } from "lucide-react";
import EditorialPage from "@/components/editorial/EditorialPage";
import EditorialHero from "@/components/editorial/EditorialHero";
import SectionBand from "@/components/editorial/SectionBand";
import FeatureSlab from "@/components/editorial/FeatureSlab";
import ProductSubnav from "@/components/editorial/ProductSubnav";
import CompareTable from "@/components/editorial/CompareTable";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { INPUT_FIELD_CLASS } from "@/utils/formClasses";
import { getConfidentialHubBundle } from "@/services/api";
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
import type {
  ConfidentialAuditEvent,
  ConfidentialHubBundle,
  FirmwareInventory,
  GpuQuotaUsage,
  KataCatalog,
  KataInventory,
  KataPreflight,
  KataWorkloadTemplate,
  MeasuredImageManifest,
  NetworkTrustScore,
  QuarantineRecord,
  SovereignConfig,
  SpireStatus,
  TeeCapabilities,
  TrustDomain,
} from "@/types";

export default function ConfidentialHub() {
  const [loading, setLoading] = useState(true);
  const [bundle, setBundle] = useState<ConfidentialHubBundle | null>(null);
  const [search, setSearch] = useState("");
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      setBundle(await getConfidentialHubBundle());
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load confidential APIs");
    } finally {
      setLoading(false);
    }
  }, []);

  const caps: TeeCapabilities | null = bundle?.capabilities ?? null;
  const fleet: NetworkTrustScore[] = bundle?.fleetTrustScores ?? [];
  const sovereign: SovereignConfig | null = bundle?.sovereign ?? null;
  const images: MeasuredImageManifest[] = bundle?.images ?? [];
  const pools: import("@/types").RuntimePoolEntry[] = bundle?.runtimePools ?? [];
  const readiness: import("@/types").FabricReadiness | null = bundle?.fabricReadiness ?? null;
  const platformSummary: import("@/types").PlatformSummary | null = bundle?.platformSummary ?? null;
  const firmwareInventory: FirmwareInventory | null = bundle?.firmwareInventory ?? null;
  const gpuQuotaUsage: GpuQuotaUsage | null = bundle?.gpuQuotaUsage ?? null;
  const kataTemplates: KataWorkloadTemplate[] = bundle?.kataTemplates ?? [];
  const kataCatalog: KataCatalog | null = bundle?.kataCatalog ?? null;
  const kataInventory: KataInventory | null = bundle?.kataInventory ?? null;
  const kataPreflight: KataPreflight | null = bundle?.kataPreflight ?? null;
  const fabricFeatureStatus: Record<string, import("@/types").FeatureStatus> =
    bundle?.fabricFeatureStatus ?? {};
  const monitoringDashboards: import("@/types").DashboardCatalogEntry[] =
    bundle?.monitoringDashboards.dashboards ?? [];
  const grafanaUrl: string | null = bundle?.monitoringDashboards.grafanaUrl ?? null;
  const trustDomains: TrustDomain[] = bundle?.trustDomains ?? [];
  const confidentialAudit: ConfidentialAuditEvent[] = bundle?.confidentialAudit ?? [];
  const spireStatus: SpireStatus | null = bundle?.spireStatus ?? null;
  const quarantine: QuarantineRecord[] = bundle?.quarantine ?? [];
  const compositeStatus: import("@/types").CompositeStatus | null = bundle?.compositeStatus ?? null;

  useEffect(() => {
    void load();
  }, [load]);

  const poolsReady =
    platformSummary?.poolsReady ??
    readiness?.runtimePools.ready ??
    pools.filter((p) => p.status.phase === "Ready").length;
  const poolsTotal =
    platformSummary?.poolsTotal ?? readiness?.runtimePools.total ?? pools.length;

  const capableNodes =
    caps?.clusters.reduce((sum, c) => sum + c.nodes_with_snp + c.nodes_with_tdx, 0) ?? 0;
  const noTeeHardware = !loading && !!caps && capableNodes === 0;

  return (
    <EditorialPage>
      <ProductSubnav
        brand="Confidential"
        brandTo="/confidential"
        links={[
          { label: "Overview", href: "#capabilities" },
          { label: "Compare", href: "#compare" },
          { label: "Fleet", href: "#ops" },
        ]}
        cta={{ label: "Create VM", to: "/vms/create" }}
      />
      <EditorialHero
        brand="Confidential"
        title="Attestation you can operate."
        lede="Fleet TEE inventory, trust scores, and sovereign status — backed by Ragnarok attestation APIs."
        actions={[
          { label: "Refresh", onClick: () => void load(), variant: "learn" },
          { label: "Create VM", to: "/vms/create", variant: "primary" },
        ]}
      />

      <SectionBand
        id="capabilities"
        title="Capabilities"
        lede="Prove what runs. Score trust before migration. Quarantine what fails."
        variant="muted"
      >
        <div className="ed-feature-grid">
          <FeatureSlab
            title="Attestation"
            description="SEV-SNP and TDX evidence collected and verified against policy."
          />
          <FeatureSlab
            title="Fleet trust"
            description="Composite trust scores across confidential VMs and nodes."
          />
          <FeatureSlab
            title="Sovereign mode"
            description="Air-gapped and sovereign attestation paths for regulated estates."
          />
        </div>
      </SectionBand>

      <SectionBand
        id="compare"
        title="Compare confidential paths"
        lede="Pick the TEE story that matches your hardware and policy."
      >
        <CompareTable
          columns={[
            { id: "snp", title: "SEV-SNP", tagline: "AMD confidential VMs." },
            { id: "tdx", title: "TDX", tagline: "Intel trust domains." },
            { id: "sovereign", title: "Sovereign", tagline: "Air-gapped attestation." },
          ]}
          rows={[
            {
              label: "Hardware",
              values: { snp: "AMD SEV-SNP", tdx: "Intel TDX", sovereign: "Either, offline" },
            },
            {
              label: "Attestation",
              values: { snp: "Yes", tdx: "Yes", sovereign: "Offline / pinned" },
            },
            {
              label: "Trust scoring",
              values: { snp: "Fleet composite", tdx: "Fleet composite", sovereign: "Policy floor" },
            },
            {
              label: "Live migrate gate",
              values: { snp: "Yes", tdx: "Yes", sovereign: "Optional" },
            },
          ]}
        />
      </SectionBand>

      <div id="ops" className="space-y-10 py-10">
      <div className="ed-wrap space-y-6">
      <CompositeModeBanner status={compositeStatus} />

      {noTeeHardware && (
        <div className="rounded-xl border border-[color-mix(in_srgb,var(--ed-warning)_35%,transparent)] bg-[color-mix(in_srgb,var(--ed-warning)_10%,transparent)] px-3 py-2 text-sm text-[var(--ed-ink)] flex items-start gap-2">
          <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5 text-[var(--ed-warning)]" />
          <span>
            No SEV-SNP or TDX capable nodes detected on any connected cluster. Confidential VM
            creation, attestation, and trust scoring need that hardware — everything below will
            show empty or unavailable until a confidential-capable node joins the cluster.
          </span>
        </div>
      )}

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="Runtime pools"
          value={loading && !platformSummary ? "…" : `${poolsReady}/${poolsTotal}`}
          hint={platformSummary?.phase ?? "Ready / total pools"}
          icon={Server}
          tone={poolsReady === poolsTotal && poolsTotal > 0 ? "success" : "warning"}
        />
        <StatTile
          label="Trust domains"
          value={platformSummary?.trustDomains ?? "—"}
          hint="Registered SPIFFE trust domains"
          icon={ShieldCheck}
          tone="info"
        />
        <StatTile
          label="Fleet trust scores"
          value={loading && !fleet.length ? "…" : fleet.length}
          hint="Confidential VMs with attestation signals"
          icon={Lock}
          tone={fleet.length > 0 ? "success" : "default"}
        />
        <StatTile
          label="Measured images"
          value={loading && !images.length ? "…" : images.length}
          hint="Signed launch digests in catalog"
          icon={Image}
          tone={images.length > 0 ? "info" : "default"}
        />
      </div>
      </div>

      <SectionCard
        title="Platform summary"
        description="Phase, fabric status, and composite linkage."
        icon={<Activity className="h-4 w-4" />}
      >
        <PlatformSummaryCard summary={platformSummary} loading={loading} />
      </SectionCard>

      <SectionCard
        title="Workload filter"
        description="Search confidential VMs in the fleet trust table below."
        icon={<ShieldCheck className="h-4 w-4" />}
      >
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Filter confidential workloads…"
          className={`${INPUT_FIELD_CLASS} w-full max-w-xl text-sm`}
        />
      </SectionCard>

      {error && (
        <div
          className="ed-wrap text-sm rounded-lg px-4 py-3"
          style={{
            color: "var(--ed-danger)",
            background: "color-mix(in srgb, var(--ed-danger) 10%, transparent)",
            border: "1px solid color-mix(in srgb, var(--ed-danger) 30%, transparent)",
          }}
        >
          {error}
        </div>
      )}

      <SectionCard
        title="Sovereign & TEE inventory"
        description="Sovereign configuration and confidential runtime capabilities."
        icon={<Lock className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
          <div className="lg:col-span-2">
            <SovereignStatusCard sovereign={sovereign} />
          </div>
          <TeeInventoryCard caps={caps} />
        </div>
      </SectionCard>

      <SectionCard
        title="Kata workloads"
        description="Inventory and workload placement for Kata confidential containers."
        icon={<Server className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <KataInventoryCard catalog={kataCatalog} inventory={kataInventory} preflight={kataPreflight} />
          <KataWorkloadCard templates={kataTemplates} />
        </div>
      </SectionCard>

      <SectionCard
        title="AI GPU & governance"
        description="GPU pool allocation and confidential governance policies."
        icon={<Activity className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <AiGpuPoolCard pools={pools} quota={gpuQuotaUsage} />
          <ConfidentialGovernanceCard domains={trustDomains} audit={confidentialAudit} />
        </div>
      </SectionCard>

      <SectionCard
        title="Fabric & runtime pools"
        description="Fabric readiness checks and runtime pool status."
        icon={<Server className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <FabricReadinessPanel readiness={readiness} />
          <RuntimePoolsCard pools={pools} loading={loading} />
        </div>
      </SectionCard>

      <SectionCard
        title="Enforcement & trust policy"
        description="Attestation enforcement mode and trust policy validation."
        icon={<ShieldCheck className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <EnforcementModePanel
            attestationMode={caps?.attestationMode}
            schedulerWebhook={caps?.schedulerWebhook}
          />
          <TrustPolicyValidateCard />
        </div>
      </SectionCard>

      <SectionCard
        title="Kata init-data wizard"
        description="Generate and validate Kata confidential init data."
        icon={<Lock className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <KataInitDataWizardCard />
        </div>
      </SectionCard>

      <SectionCard
        title="Pool administration & firmware"
        description="Runtime pool admin controls and firmware inventory."
        icon={<Server className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <RuntimePoolAdminCard pools={pools} onChanged={() => void load()} />
          <FirmwareInventoryCard inv={firmwareInventory} loading={loading} />
        </div>
      </SectionCard>

      <SectionCard
        title="SPIRE & quarantine"
        description="SPIRE agent status and fleet quarantine controls."
        icon={<ShieldCheck className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <SpireStatusCard status={spireStatus} />
          <QuarantineFleetCard records={quarantine} />
        </div>
      </SectionCard>

      <SectionCard
        title="Monitoring & fabric capabilities"
        description="Grafana dashboards and fabric capability matrix."
        icon={<Activity className="h-4 w-4" />}
      >
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <MonitoringDashboardsCard
            dashboards={monitoringDashboards}
            grafanaUrl={grafanaUrl}
            embedGrafana={false}
          />
          <FabricCapabilitiesCard features={fabricFeatureStatus} />
        </div>
      </SectionCard>

      <div className="grid grid-cols-1 xl:grid-cols-2 gap-6">
        <SectionCard
          title="Fleet trust scores"
          description="Confidential VMs with attestation and policy signals"
          icon={<ShieldCheck className="h-4 w-4" />}
        >
          {loading && !fleet.length ? (
            <p className="text-sm text-slate-400 animate-pulse">Loading…</p>
          ) : (
            <FleetTrustTable scores={fleet} search={search} />
          )}
        </SectionCard>

        <SectionCard
          title="Measured images"
          description="Signed launch digests in the image catalog"
          icon={<Image className="h-4 w-4" />}
        >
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
        </SectionCard>
      </div>
      </div>
    </EditorialPage>
  );
}
