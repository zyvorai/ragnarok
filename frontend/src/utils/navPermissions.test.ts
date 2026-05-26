// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, expect, it } from "vitest";
import { navItemAllowed, routePermission } from "./navPermissions";

describe("navItemAllowed", () => {
  const can = (perm: string) => perm === "vm_read";

  it("hides admin nav without user_manage", () => {
    expect(navItemAllowed("/users", can)).toBe(false);
    expect(navItemAllowed("/roles", can)).toBe(false);
  });

  it("shows VM list for vm_read", () => {
    expect(navItemAllowed("/vms", can)).toBe(true);
  });

  it("hides Intelligence without ai_run", () => {
    expect(navItemAllowed("/ai", can)).toBe(false);
    expect(navItemAllowed("/intelligence", can)).toBe(false);
  });
});

describe("routePermission", () => {
  it("maps create VM to vm_write", () => {
    expect(routePermission("/vms/create")).toBe("vm_write");
  });

  it("maps platform clusters to cluster_manage", () => {
    expect(routePermission("/platform/clusters")).toBe("cluster_manage");
  });
});
