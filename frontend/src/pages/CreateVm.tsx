// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Server } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import VmCreateWizard from "@/components/VmCreateWizard";

export default function CreateVm() {
  return (
    <EditorialPage>
      <PageHeader
        brand="Virtual Machines"
        title="Create a VM."
        subtitle="Provision from templates or custom configuration — confidential options included."
        icon={<Server className="h-6 w-6" />}
      />
      <div className="ed-wrap px-4 pb-16">
        <div className="ed-workbench p-4 sm:p-6">
          <VmCreateWizard />
        </div>
      </div>
    </EditorialPage>
  );
}
