// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle } from "lucide-react";
import type { CostReport } from "@/types";

interface CostTabProps {
  costReport: CostReport;
}

export default function CostTab({ costReport }: CostTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">
        AI Cost Optimization
      </h2>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6">
        <div className="border border-primary-700/20 rounded-lg p-6">
          <h3 className="font-bold mb-2 text-slate-300">Total Monthly Cost</h3>
          <p className="text-3xl font-bold text-white">
            ${costReport.total_monthly_cost.toFixed(2)}
          </p>
        </div>

        <div className="border border-success/50 rounded-lg p-6 bg-success/10">
          <h3 className="font-bold mb-2 text-success">Potential Savings</h3>
          <p className="text-3xl font-bold text-success">
            ${costReport.total_potential_savings.toFixed(2)}/month
          </p>
        </div>
      </div>

      <div className="mb-6">
        <h3 className="font-bold text-lg mb-3 text-white">Cost per VM</h3>
        <div className="space-y-2">
          {costReport.cost_per_vm.map(([vmName, cost]) => (
            <div
              key={vmName}
              className="flex justify-between items-center p-3 bg-surface-50 rounded"
            >
              <span className="font-medium text-white">{vmName}</span>
              <span className="text-slate-300">${cost.toFixed(2)}/month</span>
            </div>
          ))}
        </div>
      </div>

      <div>
        <h3 className="font-bold text-lg mb-3 text-white">Waste Analysis</h3>
        <div className="space-y-4">
          {costReport.waste_analysis.idle_vms.length > 0 && (
            <div>
              <p className="text-sm font-medium text-danger mb-2">
                Idle VMs (can be deleted):
              </p>
              <div className="flex flex-wrap gap-2">
                {costReport.waste_analysis.idle_vms.map((vm) => (
                  <span
                    key={vm}
                    className="px-3 py-1 bg-danger/20 text-danger rounded-full text-sm"
                  >
                    {vm}
                  </span>
                ))}
              </div>
            </div>
          )}

          {costReport.waste_analysis.over_provisioned_vms.length > 0 && (
            <div>
              <p className="text-sm font-medium text-warning mb-2">
                Over-provisioned VMs:
              </p>
              <div className="flex flex-wrap gap-2">
                {costReport.waste_analysis.over_provisioned_vms.map((vm) => (
                  <span
                    key={vm}
                    className="px-3 py-1 bg-warning/20 text-warning rounded-full text-sm"
                  >
                    {vm}
                  </span>
                ))}
              </div>
            </div>
          )}

          <div>
            <p className="text-sm font-medium text-slate-300 mb-2">
              Optimization Opportunities:
            </p>
            <ul className="space-y-2">
              {costReport.waste_analysis.optimization_opportunities.map(
                (opp) => (
                  <li key={opp} className="flex items-start gap-2">
                    <CheckCircle className="h-5 w-5 text-success flex-shrink-0 mt-0.5" />
                    <span className="text-slate-300">{opp}</span>
                  </li>
                ),
              )}
            </ul>
          </div>
        </div>
      </div>
    </div>
  );
}
