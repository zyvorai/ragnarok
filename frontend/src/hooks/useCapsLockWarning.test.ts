// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, afterEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useCapsLockWarning } from "@/hooks/useCapsLockWarning";

describe("useCapsLockWarning", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("reflects Caps Lock modifier state on key events", () => {
    const { result } = renderHook(() => useCapsLockWarning());

    act(() => {
      const on = new KeyboardEvent("keydown", { bubbles: true });
      Object.defineProperty(on, "getModifierState", {
        value: (key: string) => key === "CapsLock",
      });
      window.dispatchEvent(on);
    });

    expect(result.current).toBe(true);

    act(() => {
      const off = new KeyboardEvent("keyup", { bubbles: true });
      Object.defineProperty(off, "getModifierState", { value: () => false });
      window.dispatchEvent(off);
    });

    expect(result.current).toBe(false);
  });
});
