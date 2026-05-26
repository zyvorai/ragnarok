// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, beforeEach } from "vitest";
import { renderHook } from "@testing-library/react";
import { usePermissions } from "@/hooks/usePermissions";
import { useAuthStore } from "@/stores/auth";

describe("usePermissions", () => {
  beforeEach(() => {
    useAuthStore.setState({
      user: { id: "1", username: "dev", email: "d@x.com", role: "developer" },
      permissions: ["vm_read", "vm_write"],
      isAuthenticated: true,
    });
  });

  it("denies vm_delete for developer role", () => {
    const { result } = renderHook(() => usePermissions());
    expect(result.current.canDeleteVm).toBe(false);
    expect(result.current.canWriteVm).toBe(true);
  });

  it("grants vm_delete when permission is in API list", () => {
    useAuthStore.setState({ permissions: ["vm_delete", "vm_read"] });
    const { result } = renderHook(() => usePermissions());
    expect(result.current.canDeleteVm).toBe(true);
  });
});
