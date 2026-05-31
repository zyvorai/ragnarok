// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Server } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import VmCreateWizard from "@/components/VmCreateWizard";

export default function CreateVm() {
  return (
    <div className="page-frame animate-fade-in space-y-6">
      <PageHeader
        title="Create Virtual Machine"
        subtitle="Provision a new VM from templates or custom configuration."
        icon={<Server className="h-6 w-6" />}
      />
      <VmCreateWizard />
    </div>
  );
}
