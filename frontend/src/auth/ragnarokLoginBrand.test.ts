// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, afterEach } from "vitest";
import { resolveLoginAccent } from "@/auth/ragnarokLoginBrand";

describe("resolveLoginAccent", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("defaults to steel when unset", () => {
    vi.stubEnv("VITE_LOGIN_ACCENT", "");
    expect(resolveLoginAccent()).toBe("steel");
  });

  it("returns a configured accent when valid", () => {
    vi.stubEnv("VITE_LOGIN_ACCENT", "violet");
    expect(resolveLoginAccent()).toBe("violet");
  });

  it("falls back to steel for unknown values", () => {
    vi.stubEnv("VITE_LOGIN_ACCENT", "not-a-color");
    expect(resolveLoginAccent()).toBe("steel");
  });
});
