// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { Page, Route } from "@playwright/test";

export const mockUser = {
  id: "e2e-user",
  username: "e2e",
  email: "e2e@ragnarok.local",
  role: "admin",
};

export function fakeJwt(expiresInSec = 3600): string {
  const payload = Buffer.from(
    JSON.stringify({ sub: mockUser.id, exp: Math.floor(Date.now() / 1000) + expiresInSec }),
  ).toString("base64url");
  return `e30.${payload}.e2e`;
}

const mockAuthConfig = {
  oidc_enabled: false,
  oidc_authorize_url: null,
  ldap_enabled: false,
};

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({
    status,
    contentType: "application/json",
    body: JSON.stringify(body),
  });
}

async function handleApiV1(route: Route): Promise<void> {
  const url = route.request().url();
  const method = route.request().method();

  if (url.includes("/auth/config")) {
    return json(route, mockAuthConfig);
  }

  if (url.includes("/auth/refresh") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
    });
  }

  if (url.includes("/auth/login") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
      user: mockUser,
    });
  }

  if (url.includes("/auth/oidc/token") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
      user: mockUser,
    });
  }

  if (url.includes("/rbac/matrix")) {
    const perms = ["kata_read", "kata_write", "pool_manage", "user_manage"];
    return json(route, {
      roles: ["admin", "developer", "viewer"],
      valid_extra_permissions: perms,
      matrix: perms.map((permission) => ({
        permission,
        description: `${permission} (mock)`,
        admin: true,
        developer: permission.startsWith("kata_"),
        viewer: permission === "kata_read",
      })),
    });
  }

  if (url.includes("/namespaces")) {
    return json(route, {
      items: [{ name: "default", status: "Active" }],
      scoped: false,
      default_namespace: "default",
    });
  }

  if (url.includes("/auth/mfa")) {
    return json(route, { mfa_enabled: false });
  }

  if (url.includes("/auth/permissions")) {
    return json(route, {
      role: "admin",
      permissions: [
        "kata_read",
        "kata_write",
        "pool_manage",
        "user_manage",
        "settings_admin",
        "audit_read",
      ],
      allowed_namespaces: [],
      extra_permissions: [],
    });
  }

  if (url.includes("/kata/inventory")) {
    return json(route, {
      runtimeClasses: [
        { name: "kata-qemu", handler: "kata-qemu", nodeSelector: {}, matchingReadyNodes: 1 },
      ],
      readyNodes: 1,
      kataLabelledNodes: 1,
      notes: [],
    });
  }

  if (url.includes("/audit")) {
    return json(route, { entries: [], total: 0 });
  }

  if (url.includes("/settings/security")) {
    return json(route, { require_mfa: false });
  }

  return json(route, url.includes("/settings/") || url.includes("/oidc/") ? {} : []);
}

/** Stub backend endpoints used on login and shell load. */
export async function installAuthApiMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/**", handleApiV1);
  await page.route("**/ready**", (route) => json(route, { status: "ready" }));
}

/** Register after installAuthApiMocks — /ready returns unreachable. */
export async function installReadyOffline(page: Page): Promise<void> {
  await page.route("**/ready**", (route) =>
    route.fulfill({ status: 503, contentType: "application/json", body: "{}" }),
  );
}

/** Register after installReadyOffline — /ready returns ready. */
export async function installReadyOnline(page: Page): Promise<void> {
  await page.route("**/ready**", (route) => json(route, { status: "ready" }));
}

/** Register after installAuthApiMocks — /ready returns degraded. */
export async function installReadyDegraded(page: Page): Promise<void> {
  await page.route("**/ready**", (route) => json(route, { status: "degraded" }));
}

/** Register after installAuthApiMocks — delays /ready (login shows checking state). */
export async function installDelayedReady(page: Page, delayMs = 700): Promise<void> {
  await page.route("**/ready**", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, delayMs));
    return json(route, { status: "ready" });
  });
}

/** Register after installAuthApiMocks — enables SSO button on login. */
export async function installOidcEnabledMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    }),
  );
}

/** Register after installAuthApiMocks — delays OIDC config (shows loading state). */
export async function installDelayedOidcAuthConfig(
  page: Page,
  delayMs = 700,
): Promise<void> {
  await page.route("**/api/v1/auth/config**", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, delayMs));
    return json(route, {
      ...mockAuthConfig,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    });
  });
}

/** Register after installAuthApiMocks — auth config request fails. */
export async function installAuthConfigFailure(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/json",
      body: JSON.stringify({ error: "config unavailable" }),
    }),
  );
}

/** Register after installAuthApiMocks — shows LDAP hint on login. */
export async function installLdapEnabledMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      ldap_enabled: true,
    }),
  );
}

/** Register after installAuthApiMocks — LDAP hint and SSO link together. */
export async function installLdapOidcMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      ldap_enabled: true,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    }),
  );
}

/**
 * Register after installAuthApiMocks — protected APIs return 401; refresh fails.
 * Use with an expired JWT to exercise session_expired redirect.
 */
export async function installSessionExpiredApi(page: Page): Promise<void> {
  await page.route("**/api/v1/**", async (route) => {
    const url = route.request().url();
    if (url.includes("/auth/config")) {
      return json(route, mockAuthConfig);
    }
    if (url.includes("/auth/refresh")) {
      return route.fulfill({
        status: 401,
        contentType: "application/json",
        body: JSON.stringify({ error: "refresh token expired" }),
      });
    }
    return route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "unauthorized" }),
    });
  });
}

/** Register after installAuthApiMocks — forces refresh endpoint to fail. */
export async function installRefreshFailure(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/refresh**", (route) =>
    route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "refresh token expired" }),
    }),
  );
}

export const REMEMBER_USERNAME_KEY = "ragnarok.login.username";
export const REMEMBER_FLAG_KEY = "ragnarok.login.remember";

/** Override login to return HTTP 429 with Retry-After (register after installAuthApiMocks). */
export async function installLoginRateLimit(
  page: Page,
  retryAfterSec = 3,
): Promise<void> {
  await page.route("**/api/v1/auth/login**", (route) => {
    if (route.request().method() !== "POST") {
      return route.continue();
    }
    return route.fulfill({
      status: 429,
      contentType: "application/json",
      headers: { "retry-after": String(retryAfterSec) },
      body: JSON.stringify({ error: "Too many sign-in attempts" }),
    });
  });
}

export async function loginViaUi(page: Page): Promise<void> {
  await page.goto("/login");
  await page.getByRole("textbox", { name: "Username" }).fill(mockUser.username);
  await page.getByRole("textbox", { name: "Password" }).fill("secret");
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await page.waitForURL("/", { timeout: 15_000 });
}

export async function seedAuthenticatedSession(
  page: Page,
  expiresInSec = 3600,
): Promise<void> {
  const token = fakeJwt(expiresInSec);
  await page.addInitScript(
    ({ key, state }) => {
      sessionStorage.setItem(key, JSON.stringify({ state, version: 0 }));
    },
    {
      key: "ragnarok-auth",
      state: {
        token,
        refreshToken: "e2e-refresh-token",
        user: mockUser,
        permissions: [],
        isAuthenticated: true,
      },
    },
  );
}
