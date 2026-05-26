// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";

test.describe("Login MFA step", () => {
  test("mfa_required shows second factor field", async ({ page }) => {
    await page.route("**/api/v1/auth/login", async (route) => {
      await route.fulfill({
        status: 401,
        contentType: "application/json",
        body: JSON.stringify({ error: "mfa_required", code: "AUTH_ERROR", status: 401 }),
      });
    });
    await page.route("**/api/v1/auth/config", async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ oidc_enabled: false, ldap_enabled: false }),
      });
    });
    await page.goto("/login");
    await page.getByLabel(/username/i).fill("admin");
    await page.getByLabel(/password/i).fill("password");
    await page.getByRole("button", { name: /sign in/i }).click();
    await expect(page.getByPlaceholder(/authenticator|6-digit|code/i)).toBeVisible();
  });
});
