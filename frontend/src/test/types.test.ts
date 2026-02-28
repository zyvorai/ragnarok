import { describe, it, expect } from "vitest";
import type {
  VirtualMachine,
  CreateVmRequest,
  CostReport,
  Anomaly,
} from "@/types";

describe("Type definitions", () => {
  it("should create a valid VirtualMachine object", () => {
    const vm: VirtualMachine = {
      id: "test-1",
      name: "test-vm",
      namespace: "default",
      status: "running",
      cpu: 4,
      memory: "8Gi",
      disk: "100Gi",
      image: "ubuntu:22.04",
      created_at: "2024-01-01T00:00:00Z",
      updated_at: "2024-01-01T00:00:00Z",
    };
    expect(vm.name).toBe("test-vm");
    expect(vm.cpu).toBe(4);
    expect(vm.ip_address).toBeUndefined();
  });

  it("should create a valid CreateVmRequest", () => {
    const req: CreateVmRequest = {
      name: "new-vm",
      cpu: 2,
      memory: "4Gi",
      disk: "20Gi",
      image: "ubuntu:22.04",
    };
    expect(req.name).toBe("new-vm");
    expect(req.namespace).toBeUndefined();
    expect(req.auto_start).toBeUndefined();
  });

  it("should create a valid CostReport", () => {
    const report: CostReport = {
      total_monthly_cost: 500.0,
      total_potential_savings: 100.0,
      cost_per_vm: [
        ["vm-1", 250.0],
        ["vm-2", 250.0],
      ],
      cost_trends: [{ date: "2024-01", cost: 500, predicted_cost: 520 }],
      waste_analysis: {
        idle_vms: ["old-vm"],
        over_provisioned_vms: ["big-vm"],
        unused_resources_cost: 50.0,
        optimization_opportunities: ["Downsize big-vm"],
      },
    };
    expect(report.total_monthly_cost).toBe(500.0);
    expect(report.cost_per_vm).toHaveLength(2);
    expect(report.waste_analysis.idle_vms).toContain("old-vm");
  });

  it("should create a valid Anomaly", () => {
    const anomaly: Anomaly = {
      vm_name: "web-server",
      anomaly_type: "cpu_spike",
      severity: "critical",
      description: "CPU usage spike detected",
      recommended_action: "Scale up",
      confidence: 95.0,
    };
    expect(anomaly.severity).toBe("critical");
    expect(anomaly.confidence).toBeGreaterThan(90);
  });
});
