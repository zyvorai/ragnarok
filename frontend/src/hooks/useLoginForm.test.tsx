// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { renderHook, act, waitFor } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import type { TFunction } from "i18next";
import { useLoginForm } from "./useLoginForm";

const mockNavigate = vi.fn();
const mockLogin = vi.fn();
const mockPerformLogin = vi.fn();
const mockAddToast = vi.fn();

vi.mock("@/services/api", () => ({
  login: (...args: unknown[]) => mockLogin(...args),
}));

vi.mock("@/auth/session", () => ({
  performLogin: (...args: unknown[]) => mockPerformLogin(...args),
}));

vi.mock("react-router-dom", async (importOriginal) => {
  const mod = await importOriginal<typeof import("react-router-dom")>();
  return {
    ...mod,
    useNavigate: () => mockNavigate,
    useLocation: () => ({ state: { from: "/vms" }, pathname: "/login", search: "" }),
  };
});

const t = ((key: string, opts?: Record<string, unknown>) => {
  if (key === "login.welcomeUser" && opts?.name) return `Welcome back, ${opts.name}.`;
  return key;
}) as unknown as TFunction;

function wrapper({ children }: { children: React.ReactNode }) {
  return <MemoryRouter>{children}</MemoryRouter>;
}

describe("useLoginForm", () => {
  beforeEach(() => {
    mockNavigate.mockReset();
    mockLogin.mockReset();
    mockPerformLogin.mockReset();
    mockAddToast.mockReset();
    mockLogin.mockResolvedValue({
      token: "tok",
      refresh_token: "ref",
      user: { id: "1", username: "admin", email: "a@b.c", role: "admin" },
    });
  });

  it("submits credentials and navigates on success", async () => {
    const { result } = renderHook(
      () => useLoginForm(t, mockNavigate, { state: { from: "/vms" }, pathname: "/login", search: "" } as never, mockAddToast),
      { wrapper },
    );

    act(() => {
      result.current.handleUsernameChange("admin");
      result.current.setPassword("secret");
    });

    await act(async () => {
      await result.current.handleSubmit({
        preventDefault: vi.fn(),
      } as unknown as React.FormEvent);
    });

    await waitFor(() => {
      expect(mockLogin).toHaveBeenCalledWith("admin", "secret", undefined);
      expect(mockPerformLogin).toHaveBeenCalled();
      expect(mockNavigate).toHaveBeenCalledWith("/vms", { replace: true });
      expect(mockAddToast).toHaveBeenCalledWith("Welcome back, admin.", "success");
    });
  });

  it("surfaces rate-limit errors with retry seconds", async () => {
    const axios = await import("axios");
    mockLogin.mockRejectedValue(
      new axios.AxiosError("rate limited", "ERR_BAD_REQUEST", undefined, undefined, {
        status: 429,
        statusText: "Too Many Requests",
        headers: { "retry-after": "12" },
        config: {} as never,
        data: { error: "Too many sign-in attempts" },
      }),
    );

    const { result } = renderHook(
      () => useLoginForm(t, mockNavigate, { state: null, pathname: "/login", search: "" } as never, mockAddToast),
      { wrapper },
    );

    act(() => {
      result.current.handleUsernameChange("admin");
      result.current.setPassword("secret");
    });

    await act(async () => {
      await result.current.handleSubmit({
        preventDefault: vi.fn(),
      } as unknown as React.FormEvent);
    });

    await waitFor(() => {
      expect(result.current.loginError?.retryAfterSeconds).toBe(12);
    });
  });
});
