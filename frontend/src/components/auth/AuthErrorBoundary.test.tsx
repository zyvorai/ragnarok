// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import AuthErrorBoundary from "./AuthErrorBoundary";

vi.mock("react-router-dom", async (importOriginal) => {
  const mod = await importOriginal<typeof import("react-router-dom")>();
  return {
    ...mod,
    Link: ({ children, to }: { children: React.ReactNode; to: string }) => (
      <a href={to}>{children}</a>
    ),
  };
});

function ThrowingChild(): JSX.Element {
  throw new Error("render failed");
}

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string) =>
      ({
        "login.errorBoundary.title": "Sign-in unavailable",
        "login.errorBoundary.body": "Unexpected error",
        "login.errorBoundary.reload": "Reload page",
        "login.errorBoundary.tryAgain": "Try again",
        "login.errorBoundary.backToSignIn": "Back to sign in",
      })[key] ?? key,
  }),
}));

describe("AuthErrorBoundary", () => {
  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  it("renders fallback when a child throws", () => {
    render(
      <AuthErrorBoundary>
        <ThrowingChild />
      </AuthErrorBoundary>,
    );

    expect(screen.getByText("Sign-in unavailable")).toBeInTheDocument();
    expect(screen.getByText("render failed")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Reload page" })).toBeInTheDocument();
  });
});
