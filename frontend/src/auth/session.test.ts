// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach } from "vitest";

const mockLogin = vi.fn();
const mockLogout = vi.fn();
const mockBroadcastLogin = vi.fn();
const mockBroadcastLogout = vi.fn();

vi.mock("@/stores/auth", () => ({
  useAuthStore: {
    getState: () => ({
      login: mockLogin,
      logout: mockLogout,
    }),
  },
}));

vi.mock("@/auth/authBroadcast", () => ({
  broadcastAuthLogin: (...args: unknown[]) => mockBroadcastLogin(...args),
  broadcastAuthLogout: (...args: unknown[]) => mockBroadcastLogout(...args),
}));

import { performLogin, performLogout } from "./session";

const user = {
  id: "1",
  username: "admin",
  email: "a@b.c",
  role: "admin",
};

describe("session", () => {
  beforeEach(() => {
    mockLogin.mockReset();
    mockLogout.mockReset();
    mockBroadcastLogin.mockReset();
    mockBroadcastLogout.mockReset();
  });

  it("performLogin updates store and broadcasts credentials", () => {
    performLogin("tok", "ref", user);
    expect(mockLogin).toHaveBeenCalledWith("tok", "ref", user);
    expect(mockBroadcastLogin).toHaveBeenCalledWith({
      token: "tok",
      refreshToken: "ref",
      user,
    });
  });

  it("performLogin can skip broadcast for cross-tab handlers", () => {
    performLogin("tok", "ref", user, { broadcast: false });
    expect(mockLogin).toHaveBeenCalled();
    expect(mockBroadcastLogin).not.toHaveBeenCalled();
  });

  it("performLogout clears store and broadcasts", () => {
    performLogout();
    expect(mockLogout).toHaveBeenCalled();
    expect(mockBroadcastLogout).toHaveBeenCalled();
  });
});
