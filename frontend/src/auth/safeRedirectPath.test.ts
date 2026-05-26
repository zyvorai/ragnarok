// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect } from "vitest";
import {
  safeRedirectPath,
  buildLoginRedirectFrom,
  normalizeLoginUsername,
  isLoginFormValid,
} from "./safeRedirectPath";

describe("safeRedirectPath", () => {
  it("allows relative paths with query and hash", () => {
    expect(safeRedirectPath("/vms?tab=running")).toBe("/vms?tab=running");
    expect(safeRedirectPath("/vms#create")).toBe("/vms#create");
  });

  it("blocks open redirects", () => {
    expect(safeRedirectPath("//evil.com")).toBe("/");
    expect(safeRedirectPath("https://evil.com")).toBe("/");
    expect(safeRedirectPath("/\\evil")).toBe("/");
  });

  it("falls back for invalid input", () => {
    expect(safeRedirectPath(null)).toBe("/");
    expect(safeRedirectPath(undefined, "/dashboard")).toBe("/dashboard");
  });

  it("blocks auth routes as post-login targets", () => {
    expect(safeRedirectPath("/login")).toBe("/");
    expect(safeRedirectPath("/login?reason=session_expired")).toBe("/");
    expect(safeRedirectPath("/auth/callback")).toBe("/");
  });
});

describe("buildLoginRedirectFrom", () => {
  it("preserves search and hash", () => {
    expect(
      buildLoginRedirectFrom({
        pathname: "/vms",
        search: "?status=running",
        hash: "#top",
      }),
    ).toBe("/vms?status=running#top");
  });
});

describe("normalizeLoginUsername", () => {
  it("trims whitespace", () => {
    expect(normalizeLoginUsername("  admin  ")).toBe("admin");
  });
});

describe("isLoginFormValid", () => {
  it("rejects blank username", () => {
    expect(isLoginFormValid("   ", "pass")).toBe(false);
    expect(isLoginFormValid("admin", "")).toBe(false);
    expect(isLoginFormValid("admin", "x")).toBe(true);
  });
});
