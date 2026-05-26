// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import "@/i18n";
import { LoginRateLimitNotice } from "./LoginRateLimitNotice";

vi.mock("@/hooks/useRateLimitCountdown", () => ({
  useRateLimitCountdown: (seconds?: number) => seconds ?? 0,
}));

describe("LoginRateLimitNotice", () => {
  it("shows the rate-limit message and countdown", () => {
    render(
      <LoginRateLimitNotice
        message="Too many sign-in attempts"
        retryAfterSeconds={12}
      />,
    );

    expect(screen.getByRole("alert")).toHaveTextContent(/too many sign-in attempts/i);
    expect(screen.getByText(/you can try again in 12 seconds/i)).toBeInTheDocument();
  });

  it("hides countdown when remaining time is zero", () => {
    render(
      <LoginRateLimitNotice message="Too many sign-in attempts" retryAfterSeconds={0} />,
    );

    expect(screen.getByRole("alert")).toHaveTextContent(/too many sign-in attempts/i);
    expect(screen.queryByText(/you can try again in/i)).not.toBeInTheDocument();
  });
});
