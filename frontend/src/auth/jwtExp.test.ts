// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { describe, it, expect } from "vitest";
import { decodeJwtPayload, tokenExpiresAtMs, tokenExpiresWithinMs } from "./jwtExp";

function b64url(obj: object): string {
  return btoa(JSON.stringify(obj)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function fakeJwt(payload: object): string {
  return `hdr.${b64url(payload)}.sig`;
}

describe("jwtExp", () => {
  it("reads exp from a JWT payload", () => {
    const exp = Math.floor(Date.now() / 1000) + 3600;
    const token = fakeJwt({ sub: "u1", exp });
    expect(tokenExpiresAtMs(token)).toBe(exp * 1000);
  });

  it("returns null for non-JWT strings", () => {
    expect(tokenExpiresAtMs("not-a-jwt")).toBeNull();
    expect(decodeJwtPayload("x")).toBeNull();
  });

  it("detects expiry within a window", () => {
    const exp = Math.floor((Date.now() + 120_000) / 1000);
    const token = fakeJwt({ exp });
    expect(tokenExpiresWithinMs(token, 5 * 60 * 1000)).toBe(true);
    expect(tokenExpiresWithinMs(token, 30_000)).toBe(false);
  });
});
