// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect } from "vitest";
import axios from "axios";
import { parseLoginError, parseLoginErrorDetails } from "./parseLoginError";

const t = (key: string) => key;

describe("parseLoginError", () => {
  it("maps network errors", () => {
    expect(parseLoginError(new axios.AxiosError("net", "ERR_NETWORK"), t)).toBe("auth.errorNetwork");
  });

  it("maps 429", () => {
    const err = new axios.AxiosError("rate", "429", undefined, undefined, {
      status: 429,
      statusText: "Too Many Requests",
      headers: {},
      config: {} as never,
      data: {},
    });
    expect(parseLoginError(err, t)).toBe("auth.errorRateLimit");
  });

  it("maps 429 with Retry-After", () => {
    const err = new axios.AxiosError("rate", "429", undefined, undefined, {
      status: 429,
      statusText: "Too Many Requests",
      headers: { "retry-after": "30" },
      config: {} as never,
      data: {},
    });
    expect(parseLoginError(err, t)).toBe("auth.errorRateLimitSeconds");
  });

  it("maps 503", () => {
    const err = new axios.AxiosError("srv", "503", undefined, undefined, {
      status: 503,
      statusText: "Unavailable",
      headers: {},
      config: {} as never,
      data: {},
    });
    expect(parseLoginError(err, t)).toBe("auth.errorServer");
  });

  it("maps 401", () => {
    const err = new axios.AxiosError("auth", "401", undefined, undefined, {
      status: 401,
      statusText: "Unauthorized",
      headers: {},
      config: {} as never,
      data: {},
    });
    expect(parseLoginError(err, t)).toBe("auth.invalidCredentials");
  });

  it("uses API error body when present", () => {
    const err = new axios.AxiosError("auth", "401", undefined, undefined, {
      status: 401,
      statusText: "Unauthorized",
      headers: {},
      config: {} as never,
      data: { error: "Invalid username or password", code: "AUTH_ERROR" },
    });
    expect(parseLoginError(err, t)).toBe("Invalid username or password");
  });

  it("returns retryAfterSeconds for 429 with header", () => {
    const err = new axios.AxiosError("rate", "429", undefined, undefined, {
      status: 429,
      statusText: "Too Many Requests",
      headers: { "retry-after": "45" },
      config: {} as never,
      data: {},
    });
    expect(parseLoginErrorDetails(err, t).retryAfterSeconds).toBe(45);
  });

  it("uses API rate limit message", () => {
    const err = new axios.AxiosError("rate", "429", undefined, undefined, {
      status: 429,
      statusText: "Too Many Requests",
      headers: {},
      config: {} as never,
      data: { error: "Too many login attempts. Please try again later." },
    });
    expect(parseLoginError(err, t)).toBe("Too many login attempts. Please try again later.");
  });
});
