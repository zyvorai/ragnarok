import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useRateLimitCountdown } from "./useRateLimitCountdown";

describe("useRateLimitCountdown", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("counts down to zero", () => {
    const { result } = renderHook(() => useRateLimitCountdown(3));
    expect(result.current).toBe(3);
    act(() => {
      vi.advanceTimersByTime(3000);
    });
    expect(result.current).toBe(0);
  });
});
