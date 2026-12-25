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
      permissions: ["kata_read", "kata_write"],
      isAuthenticated: true,
    });
  });

  it("lets a developer write pods but not manage pools", () => {
    const { result } = renderHook(() => usePermissions());
    expect(result.current.canWriteKata).toBe(true);
    expect(result.current.canManagePools).toBe(false);
  });

  it("grants pool management when the API lists it", () => {
    useAuthStore.setState({ permissions: ["pool_manage"] });
    const { result } = renderHook(() => usePermissions());
    expect(result.current.canManagePools).toBe(true);
  });
});
