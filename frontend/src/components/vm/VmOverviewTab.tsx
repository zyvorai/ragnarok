// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import ConfidentialAttestationCard from "@/components/vm/ConfidentialAttestationCard";
import type { VirtualMachine } from "@/types";

interface VmOverviewTabProps {
  vm: VirtualMachine;
}

export default function VmOverviewTab({ vm }: VmOverviewTabProps) {
  const vmId = vm.namespace ? `${vm.namespace}/${vm.name}` : vm.name;

  return (
    <div className="space-y-6">
    {vm.confidential?.enabled && (
      <ConfidentialAttestationCard vmName={vm.name} vmId={vmId} />
    )}
    <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
      <div className="bg-surface-100 rounded-lg p-6 border border-primary-700/20">
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          Details
          {vm.attestation_state === "pending" && (
            <span className="text-xs px-2 py-0.5 rounded bg-amber-500/20 text-amber-300">
              Attestation pending
            </span>
          )}
          {vm.attestation_state === "passed" && (
            <span className="text-xs px-2 py-0.5 rounded bg-emerald-500/20 text-emerald-300">
              Attested
            </span>
          )}
        </h3>
        <dl className="space-y-3">
          {[
            { label: "Status", value: vm.status, capitalize: true },
            { label: "Namespace", value: vm.namespace },
            { label: "CPU", value: `${vm.cpu} cores` },
            { label: "Memory", value: vm.memory },
            { label: "Disk", value: vm.disk },
            { label: "Image", value: vm.image, small: true },
            { label: "IP Address", value: vm.ip_address || "-" },
            { label: "Node", value: vm.node || "-" },
            { label: "Created", value: new Date(vm.created_at).toLocaleString() },
            ...(vm.confidential?.enabled
              ? [
                  {
                    label: "Confidential",
                    value: vm.confidential.tee ?? "sev-snp",
                    capitalize: true as const,
                  },
                ]
              : []),
          ].map((item) => (
            <div key={item.label} className="flex justify-between">
              <dt className="text-slate-400">{item.label}</dt>
              <dd
                className={`text-white ${item.small ? "text-sm" : ""} ${item.capitalize ? "capitalize" : ""}`}
              >
                {item.value}
              </dd>
            </div>
          ))}
        </dl>
      </div>
      {(vm.state_intelligence?.contributing_factors?.length ?? 0) > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 mt-4">
          <h3 className="text-white font-medium text-sm mb-3">State Analysis</h3>
          <div className="space-y-2">
            {vm.state_intelligence!.contributing_factors.map((factor, i) => (
              <div key={i} className="flex items-start gap-2 text-sm">
                <span className="text-primary-400/70 text-xs uppercase font-mono w-16 shrink-0">{factor.source}</span>
                <span className="text-slate-400">{factor.message}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
    </div>
  );
}
