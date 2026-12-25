// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, expect, it } from "vitest";
import { routePermission } from "./navPermissions";

describe("routePermission", () => {
  it("protects user administration", () => {
    expect(routePermission("/users")).toBe("user_manage");
    expect(routePermission("/roles")).toBe("user_manage");
  });

  it("needs kata_read for the cluster pages", () => {
    expect(routePermission("/workloads")).toBe("kata_read");
  });

  it("leaves settings open to any signed-in user", () => {
    expect(routePermission("/settings")).toBeNull();
  });
});
