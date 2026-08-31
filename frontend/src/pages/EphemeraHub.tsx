// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { AlertTriangle } from "lucide-react";
import EditorialPage from "@/components/editorial/EditorialPage";
import EditorialHero from "@/components/editorial/EditorialHero";
import SectionBand from "@/components/editorial/SectionBand";
import FeatureSlab from "@/components/editorial/FeatureSlab";
import ProductSubnav from "@/components/editorial/ProductSubnav";
import SectionCard from "@/components/ui/SectionCard";
import EphemeraVmCard from "@/components/ephemera/EphemeraVmCard";
import EphemeraVmInventoryCard, {
  type EphemeraVmInventoryCardHandle,
} from "@/components/ephemera/EphemeraVmInventoryCard";
import { getEphemeraCapability } from "@/services/api";

export default function EphemeraHub() {
  const inventoryRef = useRef<EphemeraVmInventoryCardHandle>(null);
  const [operatorAvailable, setOperatorAvailable] = useState<boolean | null>(null);

  useEffect(() => {
    getEphemeraCapability()
      .then((r) => setOperatorAvailable(r.available))
      .catch(() => setOperatorAvailable(null));
  }, []);

  return (
    <EditorialPage>
      <ProductSubnav
        brand="Ephemera"
        brandTo="/ephemera"
        links={[
          { label: "Overview", href: "#overview" },
          { label: "Inventory", href: "#inventory" },
        ]}
        cta={{ label: "Refresh", onClick: () => inventoryRef.current?.refresh() }}
      />
      <EditorialHero
        brand="Ephemera"
        title="Disposable. By design."
        lede="Fast VMs for CI runners, golden-image testing, and sandboxed execution — alongside KubeVirt and Kata."
        actions={[{ label: "Create disposable VM", onClick: () => inventoryRef.current?.refresh(), variant: "learn" }]}
      />

      <SectionBand id="overview" title="Built for short lives" variant="muted">
        <div className="ed-feature-grid">
          <FeatureSlab
            title="CI runners"
            description="Spin up, run the job, tear down — without lingering attack surface."
          />
          <FeatureSlab
            title="Golden images"
            description="Test measured images in isolation before they touch production."
          />
          <FeatureSlab
            title="Sandboxes"
            description="QEMU, Cloud Hypervisor, or Firecracker for short-lived experiments."
          />
        </div>
      </SectionBand>

      <SectionBand align="left" id="inventory">
        {operatorAvailable === false && (
          <div className="mb-6 rounded-xl border border-[color-mix(in_srgb,var(--ed-warning)_35%,transparent)] bg-[color-mix(in_srgb,var(--ed-warning)_10%,transparent)] px-3 py-2 text-sm text-[var(--ed-ink)] flex items-start gap-2">
            <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5 text-[var(--ed-warning)]" />
            <span>
              Ephemera operator not detected on this cluster. Disposable VMs need the sibling{" "}
              <code>ephemera-kube</code> operator and its <code>DisposableVm</code> CRD installed —
              this isn&apos;t bundled with Ragnarok&apos;s own deploy, so creating a VM here will fail or sit
              at <code>Pending</code> until it&apos;s set up separately.
            </span>
          </div>
        )}

        <SectionCard title="Disposable VMs" sectionLabel="Ephemera">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <EphemeraVmInventoryCard ref={inventoryRef} />
            <EphemeraVmCard onCreated={() => inventoryRef.current?.refresh()} />
          </div>
        </SectionCard>
      </SectionBand>
    </EditorialPage>
  );
}
