// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, beforeEach } from "vitest";
import { getStatusDotColor } from "@/utils/vm";
import { AUTH_STORAGE_KEY } from "@/stores/auth";

describe("getStatusDotColor utility", () => {
  it("returns green for running", () => {
    expect(getStatusDotColor("running")).toBe("bg-green-500");
  });

  it("returns red for failed", () => {
    expect(getStatusDotColor("failed")).toBe("bg-red-500");
  });

  it("returns orange for starting", () => {
    expect(getStatusDotColor("starting")).toBe("bg-orange-500");
  });

  it("returns yellow for paused", () => {
    expect(getStatusDotColor("paused")).toBe("bg-yellow-500");
  });

  it("returns slate for stopped", () => {
    expect(getStatusDotColor("stopped")).toBe("bg-slate-500");
  });

  it("returns slate for unknown status", () => {
    expect(getStatusDotColor("unknown")).toBe("bg-slate-500");
  });
});

describe("AUTH_STORAGE_KEY constant", () => {
  it("has the expected value", () => {
    expect(AUTH_STORAGE_KEY).toBe("ragnarok-auth");
  });
});

describe("Auth token storage integration", () => {
  beforeEach(() => {
    sessionStorage.clear();
  });

  it("stores and retrieves auth data from sessionStorage", () => {
    const authData = {
      state: {
        token: "test-jwt-token",
        refreshToken: "test-refresh-token",
        user: { id: "1", username: "admin", email: "admin@test.com", role: "Admin" },
        isAuthenticated: true,
      },
      version: 0,
    };

    sessionStorage.setItem(AUTH_STORAGE_KEY, JSON.stringify(authData));
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    expect(stored).not.toBeNull();

    const parsed = JSON.parse(stored!);
    expect(parsed.state.token).toBe("test-jwt-token");
    expect(parsed.state.user.username).toBe("admin");
  });

  it("handles missing auth data gracefully", () => {
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    expect(stored).toBeNull();
  });

  it("handles corrupted auth data", () => {
    sessionStorage.setItem(AUTH_STORAGE_KEY, "not-valid-json");
    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    expect(() => JSON.parse(stored!)).toThrow();
  });
});
