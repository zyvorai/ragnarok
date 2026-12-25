// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { broadcastAuthLogin, broadcastAuthLogout, subscribeAuthBroadcast } from "./authBroadcast";

describe("authBroadcast", () => {
  const listeners: Array<(e: MessageEvent) => void> = [];
  const storage = new Map<string, string>();

  const mockChannel = {
    postMessage: (data: unknown) => {
      listeners.forEach((l) => l({ data } as MessageEvent));
    },
    addEventListener: (_: string, fn: (e: MessageEvent) => void) => {
      listeners.push(fn);
    },
    removeEventListener: (_: string, fn: (e: MessageEvent) => void) => {
      const i = listeners.indexOf(fn);
      if (i >= 0) listeners.splice(i, 1);
    },
    close: () => {},
  };

  beforeEach(() => {
    listeners.length = 0;
    storage.clear();
    vi.stubGlobal("BroadcastChannel", vi.fn(function () {
      return mockChannel;
    }));
    vi.stubGlobal("localStorage", {
      setItem: (k: string, v: string) => storage.set(k, v),
      removeItem: (k: string) => storage.delete(k),
      getItem: (k: string) => storage.get(k) ?? null,
      clear: () => storage.clear(),
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("notifies subscribers on logout", () => {
    const handler = vi.fn();
    subscribeAuthBroadcast(handler);
    broadcastAuthLogout();
    expect(handler).toHaveBeenCalledWith({ type: "logout" });
  });

  it("notifies subscribers on login with session payload", () => {
    const handler = vi.fn();
    subscribeAuthBroadcast(handler);
    const payload = {
      token: "tok",
      refreshToken: "ref",
      user: { id: "1", username: "admin", email: "a@b.c", role: "admin" },
    };
    broadcastAuthLogin(payload);
    expect(handler).toHaveBeenCalledWith({ type: "login", ...payload });
  });

  it("notifies subscribers via storage events", () => {
    const handler = vi.fn();
    subscribeAuthBroadcast(handler);
    const payload = {
      type: "login" as const,
      token: "tok",
      refreshToken: "ref",
      user: { id: "1", username: "admin", email: "a@b.c", role: "admin" },
    };
    window.dispatchEvent(
      new StorageEvent("storage", {
        key: "ragnarok-auth-bc",
        newValue: JSON.stringify({ msg: payload, t: Date.now() }),
      }),
    );
    expect(handler).toHaveBeenCalledWith(payload);
  });
});
