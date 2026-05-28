// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";

test.describe("Login MFA step", () => {
  test("mfa_required shows second factor field", async ({ page }) => {
    await page.route("**/ready", async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ status: "ready" }),
      });
    });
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
    const username = page.locator("#username");
    await expect(username).toBeEnabled();
    await username.fill("admin");
    await page.locator("#password").fill("password");
    const signIn = page.getByRole("button", { name: /sign in/i });
    await expect(signIn).toBeEnabled();
    await signIn.click();
    await expect(page.locator("#mfa-code")).toBeVisible();
  });
});
