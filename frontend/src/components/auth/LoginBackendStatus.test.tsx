// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import "@/i18n";
import { LoginBackendStatus } from "./LoginBackendStatus";

describe("LoginBackendStatus", () => {
  it("shows online status without a retry control", () => {
    render(<LoginBackendStatus status="online" onRetry={vi.fn()} />);
    expect(screen.getByText(/api reachable/i)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /^retry$/i })).not.toBeInTheDocument();
  });

  it("shows offline status with retry", () => {
    const onRetry = vi.fn();
    render(<LoginBackendStatus status="offline" onRetry={onRetry} />);
    expect(screen.getByText(/api unreachable/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /^retry$/i }));
    expect(onRetry).toHaveBeenCalledTimes(1);
  });

  it("shows degraded hint text", () => {
    render(<LoginBackendStatus status="degraded" onRetry={vi.fn()} />);
    expect(screen.getByText(/api degraded/i)).toBeInTheDocument();
    expect(screen.getByText(/dependencies are unhealthy/i)).toBeInTheDocument();
  });

  it("exposes status region and retry labels for assistive tech", () => {
    render(<LoginBackendStatus status="offline" onRetry={vi.fn()} />);
    expect(screen.getByRole("status")).toHaveAttribute("aria-label", "API unreachable");
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
  });

  it("labels checking state on the status region", () => {
    render(<LoginBackendStatus status="checking" onRetry={vi.fn()} />);
    expect(screen.getByRole("status")).toHaveAttribute(
      "aria-label",
      "Checking API connection…",
    );
  });
});
