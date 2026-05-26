// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { useAuthHydrated } from "@/hooks/useAuthHydrated";

const { hasHydrated, onFinishHydration } = vi.hoisted(() => ({
  hasHydrated: vi.fn(),
  onFinishHydration: vi.fn(),
}));

vi.mock("@/stores/auth", () => ({
  useAuthStore: {
    persist: {
      hasHydrated,
      onFinishHydration,
    },
  },
}));

describe("useAuthHydrated", () => {
  beforeEach(() => {
    hasHydrated.mockReset();
    onFinishHydration.mockReset();
  });

  it("returns true when persist has already hydrated", () => {
    hasHydrated.mockReturnValue(true);
    const { result } = renderHook(() => useAuthHydrated());
    expect(result.current).toBe(true);
    expect(onFinishHydration).not.toHaveBeenCalled();
  });

  it("becomes true after onFinishHydration fires", async () => {
    hasHydrated.mockReturnValue(false);
    onFinishHydration.mockImplementation((cb: () => void) => {
      queueMicrotask(cb);
      return () => undefined;
    });

    const { result } = renderHook(() => useAuthHydrated());
    expect(result.current).toBe(false);

    await waitFor(() => expect(result.current).toBe(true));
    expect(onFinishHydration).toHaveBeenCalled();
  });
});
