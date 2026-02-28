import { CheckCircle } from "lucide-react";
import type { CostReport } from "@/types";

interface CostTabProps {
  costReport: CostReport;
}

export default function CostTab({ costReport }: CostTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-gray-900 mb-4">
        AI Cost Optimization
      </h2>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6">
        <div className="border border-gray-200 rounded-lg p-6">
          <h3 className="font-bold mb-2">Total Monthly Cost</h3>
          <p className="text-3xl font-bold text-gray-900">
            ${costReport.total_monthly_cost.toFixed(2)}
          </p>
        </div>

        <div className="border border-green-200 rounded-lg p-6 bg-green-50">
          <h3 className="font-bold mb-2 text-green-800">Potential Savings</h3>
          <p className="text-3xl font-bold text-green-600">
            ${costReport.total_potential_savings.toFixed(2)}/month
          </p>
        </div>
      </div>

      <div className="mb-6">
        <h3 className="font-bold text-lg mb-3">Cost per VM</h3>
        <div className="space-y-2">
          {costReport.cost_per_vm.map(([vmName, cost]) => (
            <div
              key={vmName}
              className="flex justify-between items-center p-3 bg-gray-50 rounded"
            >
              <span className="font-medium">{vmName}</span>
              <span className="text-gray-900">${cost.toFixed(2)}/month</span>
            </div>
          ))}
        </div>
      </div>

      <div>
        <h3 className="font-bold text-lg mb-3">Waste Analysis</h3>
        <div className="space-y-4">
          {costReport.waste_analysis.idle_vms.length > 0 && (
            <div>
              <p className="text-sm font-medium text-red-700 mb-2">
                Idle VMs (can be deleted):
              </p>
              <div className="flex flex-wrap gap-2">
                {costReport.waste_analysis.idle_vms.map((vm) => (
                  <span
                    key={vm}
                    className="px-3 py-1 bg-red-100 text-red-800 rounded-full text-sm"
                  >
                    {vm}
                  </span>
                ))}
              </div>
            </div>
          )}

          {costReport.waste_analysis.over_provisioned_vms.length > 0 && (
            <div>
              <p className="text-sm font-medium text-yellow-700 mb-2">
                Over-provisioned VMs:
              </p>
              <div className="flex flex-wrap gap-2">
                {costReport.waste_analysis.over_provisioned_vms.map((vm) => (
                  <span
                    key={vm}
                    className="px-3 py-1 bg-yellow-100 text-yellow-800 rounded-full text-sm"
                  >
                    {vm}
                  </span>
                ))}
              </div>
            </div>
          )}

          <div>
            <p className="text-sm font-medium text-gray-700 mb-2">
              Optimization Opportunities:
            </p>
            <ul className="space-y-2">
              {costReport.waste_analysis.optimization_opportunities.map(
                (opp, idx) => (
                  <li key={idx} className="flex items-start gap-2">
                    <CheckCircle className="h-5 w-5 text-green-600 flex-shrink-0 mt-0.5" />
                    <span className="text-gray-700">{opp}</span>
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
