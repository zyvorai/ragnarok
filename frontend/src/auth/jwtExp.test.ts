import { describe, it, expect } from "vitest";
import { decodeJwtPayload, tokenExpiresAtMs } from "./jwtExp";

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
});
