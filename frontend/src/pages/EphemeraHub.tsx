// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { AlertTriangle, Timer } from "lucide-react";
import PageHeader from "@/components/PageHeader";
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
    <div>
      <PageHeader
        title="Ephemera VMs"
        subtitle="Fast, disposable VMs (QEMU / Cloud Hypervisor / Firecracker) for ephemeral CI runners, golden-image testing, and sandboxed code execution — a parallel workload type alongside KubeVirt VMs and Kata containers, not routed through RuntimeClass/CRI."
        icon={<Timer className="h-6 w-6" />}
      />

      {operatorAvailable === false && (
        <div className="mb-4 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-sm text-amber-100 flex items-start gap-2">
          <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5" />
          <span>
            Ephemera operator not detected on this cluster. Disposable VMs need the sibling{" "}
            <code>ephemera-kube</code> operator and its <code>DisposableVm</code> CRD installed —
            this isn't bundled with Ragnarok's own deploy, so creating a VM here will fail or sit
            at <code>Pending</code> until it's set up separately.
          </span>
        </div>
      )}

      <SectionCard title="Disposable VMs" sectionLabel="Ephemera">
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <EphemeraVmInventoryCard ref={inventoryRef} />
          <EphemeraVmCard onCreated={() => inventoryRef.current?.refresh()} />
        </div>
      </SectionCard>
    </div>
  );
}
