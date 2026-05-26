// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { pingBackend, reachabilityFromPing } from "./pingBackend";

describe("pingBackend", () => {
  beforeEach(() => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({
        ok: true,
        json: async () => ({ status: "ready" }),
      }),
    );
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("returns ready when API responds", async () => {
    const result = await pingBackend();
    expect(result).toEqual({ reachable: true, status: "ready" });
  });

  it("maps degraded status", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({
        ok: true,
        json: async () => ({ status: "degraded" }),
      }),
    );
    const result = await pingBackend();
    expect(reachabilityFromPing(result)).toBe("degraded");
  });

  it("returns unreachable on fetch failure", async () => {
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new Error("network")));
    const result = await pingBackend();
    expect(result.reachable).toBe(false);
    expect(reachabilityFromPing(result)).toBe("offline");
  });
});
