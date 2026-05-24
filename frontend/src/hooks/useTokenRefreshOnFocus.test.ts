import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useTokenRefreshOnFocus } from "./useTokenRefreshOnFocus";

const mockRefresh = vi.fn();
const mockUseAuthStore = vi.fn();

vi.mock("@/services/api", () => ({
  refreshAuthSession: () => mockRefresh(),
}));

vi.mock("@/auth/jwtExp", () => ({
  tokenExpiresWithinMs: () => true,
}));

vi.mock("@/stores/auth", () => ({
  useAuthStore: (selector: (s: { token: string | null; isAuthenticated: boolean }) => unknown) =>
    mockUseAuthStore(selector),
}));

describe("useTokenRefreshOnFocus", () => {
  beforeEach(() => {
    mockRefresh.mockReset();
    mockRefresh.mockResolvedValue(true);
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
});
