// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect } from "vitest";
import { friendlyPathFrom } from "./friendlyPath";

const t = (key: string) => key;

describe("friendlyPathFrom", () => {
  it("maps known paths", () => {
    expect(friendlyPathFrom("/workloads", t)).toBe("nav.workloads");
    expect(friendlyPathFrom("/", t)).toBe("nav.dashboard");
  });

  it("strips query before lookup", () => {
    expect(friendlyPathFrom("/workloads?x=1", t)).toBe("nav.workloads");
  });

  it("returns pathname for unknown routes", () => {
    expect(friendlyPathFrom("/custom/page", t)).toBe("/custom/page");
  });

  it("rejects open-redirect paths", () => {
    expect(friendlyPathFrom("//evil.com", t)).toBe("");
    expect(friendlyPathFrom("https://evil.com", t)).toBe("");
    expect(friendlyPathFrom("/login", t)).toBe("");
  });
});
