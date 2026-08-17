// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, expect, it } from "vitest";
import { computeHealthScore, computeHealthSummary, computePriorityItems } from "./dashboardHealth";
import type { CapacityForecast, ClusterMetrics, Incident, VirtualMachine } from "@/types";

function incident(overrides: Partial<Incident> = {}): Incident {
  return {
    id: "inc-1",
    incident_type: "vm_crash_loop",
    severity: "warning",
    title: "VM crash loop",
    ...overrides,
  } as Incident;
}

function vm(overrides: Partial<VirtualMachine> = {}): VirtualMachine {
  return {
    id: "vm-1",
    name: "web-1",
    namespace: "default",
    status: "running",
    cpu: 2,
    memory: "4Gi",
    disk: "20Gi",
    image: "ubuntu",
    created_at: "2026-01-01T00:00:00Z",
    updated_at: "2026-01-01T00:00:00Z",
    ...overrides,
  } as VirtualMachine;
}

describe("computeHealthScore", () => {
  it("is 100 with no failures, incidents, or pressure", () => {
    expect(computeHealthScore(0, [], null, null)).toBe(100);
  });

  it("penalizes failed VMs", () => {
    expect(computeHealthScore(2, [], null, null)).toBe(100 - 2 * 12);
  });

  it("penalizes critical incidents more than warnings", () => {
    const critical = computeHealthScore(0, [incident({ severity: "critical" })], null, null);
    const warning = computeHealthScore(0, [incident({ severity: "warning" })], null, null);
    expect(critical).toBe(85);
    expect(warning).toBe(95);
    expect(critical).toBeLessThan(warning);
  });

  it("penalizes high CPU/memory usage", () => {
    const metrics = { cpu_usage_percent: 95, memory_usage_percent: 95 } as ClusterMetrics;
    expect(computeHealthScore(0, [], metrics, null)).toBe(80);
  });

  it("does not penalize usage at or below 90%", () => {
    const metrics = { cpu_usage_percent: 90, memory_usage_percent: 90 } as ClusterMetrics;
    expect(computeHealthScore(0, [], metrics, null)).toBe(100);
  });

  it("penalizes low capacity runway under 7 days", () => {
    const capacity = { cpu_exhaustion_days: 3, memory_exhaustion_days: 3 } as CapacityForecast;
    expect(computeHealthScore(0, [], null, capacity)).toBe(84);
  });

  it("does not penalize capacity runway at or above 7 days", () => {
    const capacity = { cpu_exhaustion_days: 7, memory_exhaustion_days: 30 } as CapacityForecast;
    expect(computeHealthScore(0, [], null, capacity)).toBe(100);
  });

  it("floors at 0 rather than going negative", () => {
    const manyIncidents = Array.from({ length: 10 }, () => incident({ severity: "critical" }));
    expect(computeHealthScore(20, manyIncidents, null, null)).toBe(0);
  });
});

describe("computeHealthSummary", () => {
  it("reports all-clear when nothing is wrong", () => {
    expect(computeHealthSummary(0, 0, 0)).toBe("Fleet is healthy — no urgent issues detected.");
  });

  it("pluralizes failed VMs and incidents correctly", () => {
    expect(computeHealthSummary(1, 1, 0)).toBe("1 failed VM · 1 open incident");
    expect(computeHealthSummary(2, 3, 0)).toBe("2 failed VMs · 3 open incidents");
  });

  it("includes the running count when present", () => {
    expect(computeHealthSummary(0, 0, 5)).toBe("5 running");
  });

  it("joins multiple parts with a middle dot", () => {
    expect(computeHealthSummary(1, 1, 5)).toBe("1 failed VM · 1 open incident · 5 running");
  });
});

describe("computePriorityItems", () => {
  it("returns an empty list when nothing needs attention", () => {
    expect(computePriorityItems([], [], null)).toEqual([]);
  });

  it("surfaces failed VMs first, capped at 3", () => {
    const failedVms = Array.from({ length: 5 }, (_, i) =>
      vm({ id: `vm-${i}`, name: `web-${i}`, status: "failed" }),
    );
    const items = computePriorityItems(failedVms, [], null);
    expect(items).toHaveLength(3);
    expect(items.every((i) => i.icon === "vm" && i.state === "hot")).toBe(true);
  });

  it("ignores non-failed VMs", () => {
    expect(computePriorityItems([vm({ status: "running" })], [], null)).toEqual([]);
  });

  it("marks critical incidents hot and others warn", () => {
    const items = computePriorityItems(
      [],
      [incident({ id: "i1", severity: "critical" }), incident({ id: "i2", severity: "warning" })],
      null,
    );
    expect(items.find((i) => i.id === "inc-i1")?.state).toBe("hot");
    expect(items.find((i) => i.id === "inc-i2")?.state).toBe("warn");
  });

  it("flags low capacity runway, hot under 7 days and warn under 14", () => {
    const hot = computePriorityItems([], [], { cpu_exhaustion_days: 3 } as CapacityForecast);
    const warn = computePriorityItems([], [], { cpu_exhaustion_days: 10 } as CapacityForecast);
    const clear = computePriorityItems([], [], { cpu_exhaustion_days: 30 } as CapacityForecast);
    expect(hot.find((i) => i.id === "cap-cpu")?.state).toBe("hot");
    expect(warn.find((i) => i.id === "cap-cpu")?.state).toBe("warn");
    expect(clear.find((i) => i.id === "cap-cpu")).toBeUndefined();
  });

  it("caps the combined list at 5 items, failed VMs and incidents before capacity", () => {
    const failedVms = Array.from({ length: 3 }, (_, i) => vm({ id: `vm-${i}`, status: "failed" }));
    const incidents = Array.from({ length: 3 }, (_, i) => incident({ id: `i${i}` }));
    const capacity = {
      cpu_exhaustion_days: 3,
      memory_exhaustion_days: 3,
    } as CapacityForecast;
    const items = computePriorityItems(failedVms, incidents, capacity);
    expect(items).toHaveLength(5);
    expect(items.filter((i) => i.icon === "capacity")).toHaveLength(0);
  });
});
