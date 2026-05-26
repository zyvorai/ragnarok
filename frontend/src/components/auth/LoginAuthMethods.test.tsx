// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import "@/i18n";
import { LoginAuthMethods } from "./LoginAuthMethods";

describe("LoginAuthMethods", () => {
  it("shows a config error message and retry control", () => {
    const onRetry = vi.fn();
    render(
      <LoginAuthMethods
        loading={false}
        configError
        onRetry={onRetry}
        localEnabled
        oidcEnabled={false}
        ldapEnabled={false}
      />,
    );

    expect(screen.getByText(/could not load sign-in options/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /reload options/i }));
    expect(onRetry).toHaveBeenCalledTimes(1);
  });

  it("shows loading state", () => {
    render(
      <LoginAuthMethods
        loading
        localEnabled
        oidcEnabled={false}
        ldapEnabled={false}
      />,
    );
    expect(screen.getByText(/loading sign-in options/i)).toBeInTheDocument();
  });

  it("lists enabled sign-in methods", () => {
    render(
      <LoginAuthMethods
        loading={false}
        localEnabled
        oidcEnabled
        ldapEnabled
      />,
    );

    expect(screen.getByRole("list", { name: /available sign-in methods/i })).toBeInTheDocument();
    expect(screen.getByText("Local")).toBeInTheDocument();
    expect(screen.getByText("SSO")).toBeInTheDocument();
    expect(screen.getByText("LDAP")).toBeInTheDocument();
  });
});
