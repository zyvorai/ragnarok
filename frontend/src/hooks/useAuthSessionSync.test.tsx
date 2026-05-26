// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";
import { render } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import type { AuthBroadcastMessage } from "@/auth/authBroadcast";
import { useAuthSessionSync } from "./useAuthSessionSync";

const mockNavigate = vi.fn();
const mockPerformLogin = vi.fn();
const mockLogout = vi.fn();
const mockAddToast = vi.fn();
let broadcastHandler: ((msg: AuthBroadcastMessage) => void) | null = null;
let isAuthenticated = false;

vi.mock("react-router-dom", async (importOriginal) => {
  const mod = await importOriginal<typeof import("react-router-dom")>();
  return {
    ...mod,
    useNavigate: () => mockNavigate,
  };
});

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string) => key,
  }),
}));

vi.mock("@/auth/authBroadcast", () => ({
  subscribeAuthBroadcast: (handler: (msg: AuthBroadcastMessage) => void) => {
    broadcastHandler = handler;
    return () => {
      broadcastHandler = null;
    };
  },
}));

vi.mock("@/auth/session", () => ({
  performLogin: (...args: unknown[]) => mockPerformLogin(...args),
}));

vi.mock("@/stores/auth", () => ({
  useAuthStore: {
    getState: () => ({
      get isAuthenticated() {
        return isAuthenticated;
      },
      logout: mockLogout,
    }),
  },
}));

vi.mock("@/stores/toast", () => ({
  useToastStore: (selector: (s: { addToast: typeof mockAddToast }) => unknown) =>
    selector({ addToast: mockAddToast }),
}));

function SyncHost() {
  useAuthSessionSync();
  return null;
}

describe("useAuthSessionSync", () => {
  beforeEach(() => {
    isAuthenticated = false;
    mockNavigate.mockReset();
    mockPerformLogin.mockReset();
    mockLogout.mockReset();
    mockAddToast.mockReset();
    broadcastHandler = null;
    Object.defineProperty(window, "location", {
      configurable: true,
      value: { ...window.location, pathname: "/login" },
    });
  });

  it("logs out and redirects on broadcast logout", () => {
    Object.defineProperty(window, "location", {
      configurable: true,
      value: { ...window.location, pathname: "/vms" },
    });

    render(
      <MemoryRouter>
        <SyncHost />
      </MemoryRouter>,
    );

    broadcastHandler?.({ type: "logout" });
    expect(mockLogout).toHaveBeenCalled();
    expect(mockNavigate).toHaveBeenCalledWith(
      "/login",
      expect.objectContaining({ replace: true }),
    );
  });

  it("applies login from another tab on the sign-in page", () => {
    render(
      <MemoryRouter>
        <SyncHost />
      </MemoryRouter>,
    );

    broadcastHandler?.({
      type: "login",
      token: "tok",
      refreshToken: "ref",
      user: { id: "1", username: "admin", email: "a@b.c", role: "admin" },
    });

    expect(mockPerformLogin).toHaveBeenCalledWith(
      "tok",
      "ref",
      { id: "1", username: "admin", email: "a@b.c", role: "admin" },
      { broadcast: false },
    );
    expect(mockAddToast).toHaveBeenCalledWith("login.signedInOtherTab", "success");
    expect(mockNavigate).toHaveBeenCalledWith("/", { replace: true });
  });

  it("does not navigate on logout when already on an auth route", () => {
    render(
      <MemoryRouter>
        <SyncHost />
      </MemoryRouter>,
    );

    broadcastHandler?.({ type: "logout" });
    expect(mockLogout).toHaveBeenCalled();
    expect(mockNavigate).not.toHaveBeenCalled();
  });

  it("ignores login broadcast when already authenticated", () => {
    isAuthenticated = true;

    render(
      <MemoryRouter>
        <SyncHost />
      </MemoryRouter>,
    );

    broadcastHandler?.({
      type: "login",
      token: "tok",
      refreshToken: "ref",
      user: { id: "1", username: "admin", email: "a@b.c", role: "admin" },
    });

    expect(mockPerformLogin).not.toHaveBeenCalled();
    expect(mockNavigate).not.toHaveBeenCalled();
    expect(mockAddToast).not.toHaveBeenCalled();
  });
});
