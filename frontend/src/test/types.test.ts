// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, beforeEach } from "vitest";
import { useAuthStore, AUTH_STORAGE_KEY } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";

describe("Auth store", () => {
  beforeEach(() => {
    sessionStorage.clear();
    // Reset store to initial state
    useAuthStore.setState({
      token: null,
      refreshToken: null,
      user: null,
      isAuthenticated: false,
    });
  });

  it("starts unauthenticated", () => {
    const state = useAuthStore.getState();
    expect(state.isAuthenticated).toBe(false);
    expect(state.token).toBeNull();
    expect(state.user).toBeNull();
  });

  it("login sets token, user, and isAuthenticated", () => {
    const user = { id: "1", username: "admin", email: "admin@test.com", role: "Admin" };
    useAuthStore.getState().login("jwt-token", "refresh-token", user);

    const state = useAuthStore.getState();
    expect(state.isAuthenticated).toBe(true);
    expect(state.token).toBe("jwt-token");
    expect(state.refreshToken).toBe("refresh-token");
    expect(state.user?.username).toBe("admin");
  });

  it("logout clears all auth state", () => {
    const user = { id: "1", username: "admin", email: "admin@test.com", role: "Admin" };
    useAuthStore.getState().login("jwt-token", "refresh-token", user);
    useAuthStore.getState().logout();

    const state = useAuthStore.getState();
    expect(state.isAuthenticated).toBe(false);
    expect(state.token).toBeNull();
    expect(state.refreshToken).toBeNull();
    expect(state.user).toBeNull();
  });

  it("setToken updates only the access token", () => {
    const user = { id: "1", username: "admin", email: "admin@test.com", role: "Admin" };
    useAuthStore.getState().login("old-token", "refresh-token", user);
    useAuthStore.getState().setToken("new-token");

    const state = useAuthStore.getState();
    expect(state.token).toBe("new-token");
    expect(state.refreshToken).toBe("refresh-token");
    expect(state.user?.username).toBe("admin");
  });

  it("persists to sessionStorage with correct key", () => {
    const user = { id: "1", username: "admin", email: "admin@test.com", role: "Admin" };
    useAuthStore.getState().login("jwt-token", "refresh-token", user);

    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    expect(stored).not.toBeNull();
    const parsed = JSON.parse(stored!);
    expect(parsed.state.token).toBe("jwt-token");
  });

  it("does not persist functions to sessionStorage", () => {
    const user = { id: "1", username: "admin", email: "admin@test.com", role: "Admin" };
    useAuthStore.getState().login("jwt-token", "refresh-token", user);

    const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
    const parsed = JSON.parse(stored!);
    expect(parsed.state.login).toBeUndefined();
    expect(parsed.state.logout).toBeUndefined();
    expect(parsed.state.setToken).toBeUndefined();
  });
});

describe("Toast store", () => {
  beforeEach(() => {
    useToastStore.setState({ toasts: [] });
  });

  it("starts with empty toasts", () => {
    expect(useToastStore.getState().toasts).toHaveLength(0);
  });

  it("addToast adds a toast with correct properties", () => {
    useToastStore.getState().addToast("Test message", "success");

    const toasts = useToastStore.getState().toasts;
    expect(toasts).toHaveLength(1);
    expect(toasts[0].message).toBe("Test message");
    expect(toasts[0].type).toBe("success");
    expect(toasts[0].id).toBeTruthy();
  });

  it("addToast defaults to info type", () => {
    useToastStore.getState().addToast("Info message");

    const toasts = useToastStore.getState().toasts;
    expect(toasts[0].type).toBe("info");
  });

  it("generates unique IDs for each toast", () => {
    useToastStore.getState().addToast("Message 1");
    useToastStore.getState().addToast("Message 2");

    const toasts = useToastStore.getState().toasts;
    expect(toasts).toHaveLength(2);
    expect(toasts[0].id).not.toBe(toasts[1].id);
  });

  it("removeToast removes the correct toast", () => {
    useToastStore.getState().addToast("Keep me", "info");
    useToastStore.getState().addToast("Remove me", "error");

    const toasts = useToastStore.getState().toasts;
    const removeId = toasts[1].id;

    useToastStore.getState().removeToast(removeId);

    const remaining = useToastStore.getState().toasts;
    expect(remaining).toHaveLength(1);
    expect(remaining[0].message).toBe("Keep me");
  });

  it("supports multiple toast types", () => {
    useToastStore.getState().addToast("Success", "success");
    useToastStore.getState().addToast("Error", "error");
    useToastStore.getState().addToast("Info", "info");

    const toasts = useToastStore.getState().toasts;
    expect(toasts).toHaveLength(3);
    expect(toasts.map((t) => t.type)).toEqual(["success", "error", "info"]);
  });
});
