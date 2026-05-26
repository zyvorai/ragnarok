// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import api, { refreshAuthSession } from "@/services/api";
import { AUTH_STORAGE_KEY } from "@/stores/auth";

const setToken = vi.fn();

vi.mock("@/stores/auth", async (importOriginal) => {
  const mod = await importOriginal<typeof import("@/stores/auth")>();
  return {
    ...mod,
    useAuthStore: {
      getState: () => ({
        setToken,
      }),
    },
  };
});

describe("refreshAuthSession", () => {
  beforeEach(() => {
    setToken.mockReset();
    sessionStorage.setItem(
      AUTH_STORAGE_KEY,
      JSON.stringify({
        state: { token: "old-token", refreshToken: "refresh-1" },
        version: 0,
      }),
    );
  });

  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("updates token in storage and store on success", async () => {
    vi.spyOn(api, "post").mockResolvedValue({ data: { token: "new-token" } });

    const ok = await refreshAuthSession();

    expect(ok).toBe(true);
    expect(setToken).toHaveBeenCalledWith("new-token");
    const stored = JSON.parse(sessionStorage.getItem(AUTH_STORAGE_KEY) ?? "{}");
    expect(stored.state.token).toBe("new-token");
  });

  it("returns false when refresh token is missing", async () => {
    sessionStorage.setItem(
      AUTH_STORAGE_KEY,
      JSON.stringify({ state: { token: "old-token" }, version: 0 }),
    );
    const post = vi.spyOn(api, "post");

    const ok = await refreshAuthSession();

    expect(ok).toBe(false);
    expect(post).not.toHaveBeenCalled();
  });

  it("returns false when the API rejects", async () => {
    vi.spyOn(api, "post").mockRejectedValue(new Error("unauthorized"));

    const ok = await refreshAuthSession();

    expect(ok).toBe(false);
    expect(setToken).not.toHaveBeenCalled();
  });
});
