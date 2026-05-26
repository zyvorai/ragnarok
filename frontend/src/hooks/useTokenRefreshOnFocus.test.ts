// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useTokenRefreshOnFocus } from "./useTokenRefreshOnFocus";

const mockRefresh = vi.fn();
const mockUseAuthStore = vi.fn();
const mockExpiresWithin = vi.fn();

vi.mock("@/services/api", () => ({
  refreshAuthSession: () => mockRefresh(),
}));

vi.mock("@/auth/jwtExp", () => ({
  tokenExpiresWithinMs: (...args: unknown[]) => mockExpiresWithin(...args),
}));

vi.mock("@/stores/auth", () => ({
  useAuthStore: (selector: (s: { token: string | null; isAuthenticated: boolean }) => unknown) =>
    mockUseAuthStore(selector),
}));

describe("useTokenRefreshOnFocus", () => {
  beforeEach(() => {
    mockRefresh.mockReset();
    mockRefresh.mockResolvedValue(true);
    mockExpiresWithin.mockReturnValue(true);
    mockUseAuthStore.mockImplementation((selector) =>
      selector({ token: "jwt", isAuthenticated: true }),
    );
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => "visible",
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("refreshes when the window gains focus", async () => {
    renderHook(() => useTokenRefreshOnFocus());

    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });

    expect(mockRefresh).toHaveBeenCalledTimes(1);
  });

  it("refreshes on visibilitychange when the tab becomes visible", async () => {
    renderHook(() => useTokenRefreshOnFocus());

    await act(async () => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    expect(mockRefresh).toHaveBeenCalledTimes(1);
  });

  it("does not refresh when the token is not expiring soon", async () => {
    mockExpiresWithin.mockReturnValue(false);
    renderHook(() => useTokenRefreshOnFocus());

    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });

    expect(mockRefresh).not.toHaveBeenCalled();
  });

  it("does not refresh while the document is hidden", async () => {
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => "hidden",
    });
    renderHook(() => useTokenRefreshOnFocus());

    await act(async () => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    expect(mockRefresh).not.toHaveBeenCalled();
  });
});
