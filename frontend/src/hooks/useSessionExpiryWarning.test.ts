// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act, waitFor } from "@testing-library/react";
import { useSessionExpiryWarning } from "@/hooks/useSessionExpiryWarning";

const mockRefresh = vi.fn();
const mockUseAuthStore = vi.fn();

vi.mock("@/services/api", () => ({
  refreshAuthSession: () => mockRefresh(),
}));

vi.mock("@/hooks/useIdleSessionExtend", () => ({
  useIdleSessionExtend: vi.fn(),
}));

vi.mock("@/stores/auth", () => ({
  useAuthStore: (selector: (s: { token: string | null; isAuthenticated: boolean }) => unknown) =>
    mockUseAuthStore(selector),
}));

function jwtExpiringIn(sec: number): string {
  const exp = Math.floor(Date.now() / 1000) + sec;
  const payload = btoa(JSON.stringify({ exp }))
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/, "");
  return `hdr.${payload}.sig`;
}

describe("useSessionExpiryWarning", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    mockRefresh.mockReset();
    mockRefresh.mockResolvedValue(false);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("is visible when the token expires within five minutes", async () => {
    const token = jwtExpiringIn(120);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ token, isAuthenticated: true }),
    );
    const { result } = renderHook(() => useSessionExpiryWarning());

    await waitFor(() => expect(result.current.visible).toBe(true));
    expect(result.current.secondsLeft).toBeGreaterThan(0);
  });

  it("is hidden when the token expires later than five minutes", async () => {
    const token = jwtExpiringIn(600);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ token, isAuthenticated: true }),
    );
    const { result } = renderHook(() => useSessionExpiryWarning());

    await waitFor(() => expect(result.current.visible).toBe(false));
  });

  it("hides after dismiss until the token expiry changes", async () => {
    const token = jwtExpiringIn(120);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ token, isAuthenticated: true }),
    );
    const { result } = renderHook(() => useSessionExpiryWarning());

    await waitFor(() => expect(result.current.visible).toBe(true));
    act(() => result.current.dismiss());
    expect(result.current.visible).toBe(false);
  });

  it("extendSession delegates to refreshAuthSession", async () => {
    mockRefresh.mockResolvedValue(true);
    const token = jwtExpiringIn(120);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ token, isAuthenticated: true }),
    );
    const { result } = renderHook(() => useSessionExpiryWarning());

    await waitFor(() => expect(result.current.visible).toBe(true));
    let ok = false;
    await act(async () => {
      ok = await result.current.extendSession();
    });
    expect(ok).toBe(true);
    expect(mockRefresh).toHaveBeenCalled();
  });
});
