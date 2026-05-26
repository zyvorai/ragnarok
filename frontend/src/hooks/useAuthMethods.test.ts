// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act, waitFor } from "@testing-library/react";
import { useAuthMethods } from "@/hooks/useAuthMethods";

const mockGetAuthConfig = vi.fn();

vi.mock("@/services/api", () => ({
  getAuthConfig: () => mockGetAuthConfig(),
}));

describe("useAuthMethods", () => {
  beforeEach(() => {
    mockGetAuthConfig.mockReset();
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => "visible",
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("loads auth config on mount", async () => {
    mockGetAuthConfig.mockResolvedValue({
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth",
      ldap_enabled: false,
    });

    const { result } = renderHook(() => useAuthMethods());

    await waitFor(() => expect(result.current.loading).toBe(false));
    expect(result.current.oidcEnabled).toBe(true);
    expect(result.current.error).toBe(false);
  });

  it("retries when the tab becomes visible after a load error", async () => {
    mockGetAuthConfig
      .mockRejectedValueOnce(new Error("network"))
      .mockResolvedValueOnce({
        oidc_enabled: false,
        ldap_enabled: true,
      });

    const { result } = renderHook(() => useAuthMethods());
    await waitFor(() => expect(result.current.error).toBe(true));
    expect(mockGetAuthConfig).toHaveBeenCalledTimes(1);

    act(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    await waitFor(() => expect(result.current.error).toBe(false));
    expect(result.current.ldapEnabled).toBe(true);
    expect(mockGetAuthConfig).toHaveBeenCalledTimes(2);
  });
});
