// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useRef } from "react";
import { Timer } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import SectionCard from "@/components/ui/SectionCard";
import EphemeraVmCard from "@/components/ephemera/EphemeraVmCard";
import EphemeraVmInventoryCard, {
  type EphemeraVmInventoryCardHandle,
} from "@/components/ephemera/EphemeraVmInventoryCard";

export default function EphemeraHub() {
  const inventoryRef = useRef<EphemeraVmInventoryCardHandle>(null);

  return (
    <div>
      <PageHeader
        title="Ephemera VMs"
        subtitle="Fast, disposable VMs (QEMU / Cloud Hypervisor / Firecracker) for ephemeral CI runners, golden-image testing, and sandboxed code execution — a parallel workload type alongside KubeVirt VMs and Kata containers, not routed through RuntimeClass/CRI."
        icon={<Timer className="h-6 w-6" />}
      />

      <SectionCard title="Disposable VMs" sectionLabel="Ephemera">
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <EphemeraVmInventoryCard ref={inventoryRef} />
          <EphemeraVmCard onCreated={() => inventoryRef.current?.refresh()} />
        </div>
      </SectionCard>
    </div>
  );
}
