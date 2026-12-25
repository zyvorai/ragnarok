// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, mockUser, fakeJwt } from "../fixtures/mockApi";

const viewerPermissions = {
  role: "viewer",
  permissions: ["kata_read"],
  allowed_namespaces: [],
  extra_permissions: [],
};

test.describe("Settings sessions (viewer)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await page.route("**/api/v1/auth/permissions**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(viewerPermissions),
      }),
    );
    await page.route("**/api/v1/auth/sessions**", (route) =>
      route.fulfill({ status: 200, contentType: "application/json", body: "[]" }),
    );
    await page.route("**/api/v1/auth/mfa/**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ mfa_enabled: false, backup_codes_remaining: 0 }),
      }),
    );
    await page.addInitScript(
      ({ key, token, refresh, user }) => {
        sessionStorage.setItem(
          key,
          JSON.stringify({
            state: {
              token,
              refreshToken: refresh,
              user,
              permissions: ["kata_read"],
              allowedNamespaces: [],
              isAuthenticated: true,
            },
            version: 0,
          }),
        );
      },
      {
        key: "ragnarok-auth",
        token: fakeJwt(),
        refresh: "e2e-refresh",
        user: { ...mockUser, role: "viewer" },
      },
    );
    await page.goto("/settings");
  });

  test("account tab shows sessions panel", async ({ page }) => {
    await expect(page.getByRole("heading", { name: /Settings/i })).toBeVisible();
    await expect(page.getByText(/Active sessions/i)).toBeVisible();
  });

  test("administration tab hidden for viewer", async ({ page }) => {
    await expect(page.getByRole("button", { name: /Administration/i })).toHaveCount(0);
  });
});
