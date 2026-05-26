// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act, waitFor } from "@testing-library/react";
import { useIdleSessionExtend } from "@/hooks/useIdleSessionExtend";

describe("useIdleSessionExtend", () => {
  let onExtend: ReturnType<typeof vi.fn>;

  beforeEach(() => {
    onExtend = vi.fn().mockResolvedValue(true);
  });

  afterEach(() => {
    document.body.replaceChildren();
  });

  it("does not extend when activity originates inside the expiry banner", async () => {
    renderHook(() => useIdleSessionExtend(true, onExtend));

    const banner = document.createElement("div");
    banner.setAttribute("data-session-expiry-banner", "");
    const button = document.createElement("button");
    banner.appendChild(button);
    document.body.appendChild(banner);

    act(() => {
      button.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    });

    expect(onExtend).not.toHaveBeenCalled();
  });

  it("extends on activity outside the banner when active", async () => {
    renderHook(() => useIdleSessionExtend(true, onExtend));

    act(() => {
      document.body.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    });

    await waitFor(() => expect(onExtend).toHaveBeenCalledTimes(1));
  });

  it("does not extend when inactive", () => {
    renderHook(() => useIdleSessionExtend(false, onExtend));

    act(() => {
      document.body.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    });

    expect(onExtend).not.toHaveBeenCalled();
  });
});
