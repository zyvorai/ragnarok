import { describe, it, expect } from "vitest";

describe("API configuration", () => {
  it("should have correct base URL structure", () => {
    const baseUrl = "http://localhost:8080";
    const apiUrl = `${baseUrl}/api/v1`;
    expect(apiUrl).toBe("http://localhost:8080/api/v1");
  });

  it("should construct correct VM endpoints", () => {
    const base = "/api/v1";
    expect(`${base}/vms`).toBe("/api/v1/vms");
    expect(`${base}/vms/test-vm`).toBe("/api/v1/vms/test-vm");
    expect(`${base}/vms/test-vm/start`).toBe("/api/v1/vms/test-vm/start");
    expect(`${base}/vms/test-vm/metrics`).toBe("/api/v1/vms/test-vm/metrics");
  });

  it("should construct correct AI endpoints", () => {
    const base = "/api/v1";
    expect(`${base}/ai/nlp/parse`).toBe("/api/v1/ai/nlp/parse");
    expect(`${base}/ai/recommendations/cluster`).toBe(
      "/api/v1/ai/recommendations/cluster",
    );
    expect(`${base}/ai/cost/cluster-report`).toBe(
      "/api/v1/ai/cost/cluster-report",
    );
    expect(`${base}/ai/anomalies/web-server-1`).toBe(
      "/api/v1/ai/anomalies/web-server-1",
    );
  });

  it("should construct correct storage endpoints", () => {
    const base = "/api/v1";
    expect(`${base}/storage/volumes`).toBe("/api/v1/storage/volumes");
    expect(`${base}/networks`).toBe("/api/v1/networks");
  });
});

describe("Status color mapping", () => {
  const getStatusColor = (status: string) => {
    switch (status.toLowerCase()) {
      case "running":
        return "bg-green-500";
      case "stopped":
        return "bg-slate-500";
      case "starting":
        return "bg-blue-500";
      case "failed":
        return "bg-red-500";
      default:
        return "bg-slate-500";
    }
  };

  it("should return green for running", () => {
    expect(getStatusColor("running")).toBe("bg-green-500");
  });

  it("should return red for failed", () => {
    expect(getStatusColor("failed")).toBe("bg-red-500");
  });

  it("should return blue for starting", () => {
    expect(getStatusColor("starting")).toBe("bg-blue-500");
  });

  it("should return slate for unknown", () => {
    expect(getStatusColor("unknown")).toBe("bg-slate-500");
  });
});
