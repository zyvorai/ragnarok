// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act, waitFor } from "@testing-library/react";
import { useLoginReachability } from "@/hooks/useLoginReachability";

const mockPing = vi.fn();

vi.mock("@/auth/pingBackend", () => ({
  pingBackend: (...args: unknown[]) => mockPing(...args),
  reachabilityFromPing: (result: { reachable: boolean; status?: string }) => {
    if (!result.reachable) return "offline";
    if (result.status === "degraded") return "degraded";
    return "online";
  },
}));

describe("useLoginReachability", () => {
  beforeEach(() => {
    mockPing.mockReset();
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => "visible",
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("starts checking and resolves to online when the API is reachable", async () => {
    mockPing.mockResolvedValue({ reachable: true, status: "ready" });
    const { result } = renderHook(() => useLoginReachability());

    await waitFor(() => expect(result.current.status).toBe("online"));
    expect(mockPing).toHaveBeenCalledTimes(1);
  });

  it("retries when the tab becomes visible after an offline result", async () => {
    mockPing
      .mockResolvedValueOnce({ reachable: false })
      .mockResolvedValueOnce({ reachable: true, status: "ready" });

    const { result } = renderHook(() => useLoginReachability());
    await waitFor(() => expect(result.current.status).toBe("offline"));
    expect(mockPing).toHaveBeenCalledTimes(1);

    act(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    await waitFor(() => expect(result.current.status).toBe("online"));
    expect(mockPing).toHaveBeenCalledTimes(2);
  });
});
