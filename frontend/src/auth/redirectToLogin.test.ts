import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { isAuthPath, redirectToLogin } from "./redirectToLogin";

describe("redirectToLogin", () => {
  const assign = vi.fn();

  beforeEach(() => {
    assign.mockClear();
    vi.stubGlobal("location", {
      pathname: "/vms",
      assign,
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("isAuthPath matches login and callback routes", () => {
    expect(isAuthPath("/login")).toBe(true);
    expect(isAuthPath("/auth/callback")).toBe(true);
    expect(isAuthPath("/vms")).toBe(false);
  });

  it("redirects with session_expired reason", () => {
    redirectToLogin("session_expired");
    expect(assign).toHaveBeenCalledWith("/login?reason=session_expired");
  });

  it("skips redirect when already on login", () => {
    vi.stubGlobal("location", { pathname: "/login", assign });
    redirectToLogin("session_expired");
    expect(assign).not.toHaveBeenCalled();
  });
});
