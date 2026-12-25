// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Auth UX", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("login form has core controls and a11y", async ({ page }) => {
    await page.goto("/login");

    await expect(page.locator('meta[name="robots"]')).toHaveAttribute(
      "content",
      /noindex/i,
    );
    await expect(page.getByRole("link", { name: /skip to sign in/i })).toBeVisible();
    await expect(page.getByRole("textbox", { name: "Username" })).toBeVisible();
    await expect(page.locator("#password")).toBeVisible();
    await expect(page.getByRole("button", { name: "Sign in", exact: true })).toBeVisible();
    await expect(page.getByRole("checkbox", { name: /remember username/i })).toBeVisible();
  });

  test("password visibility toggle works", async ({ page }) => {
    await page.goto("/login");
    const password = page.locator("#password");
    await password.fill("secret");
    await expect(password).toHaveAttribute("type", "password");

    await page.getByRole("button", { name: /show password/i }).click();
    await expect(password).toHaveAttribute("type", "text");

    await page.getByRole("button", { name: /hide password/i }).click();
    await expect(password).toHaveAttribute("type", "password");
  });

  test("shows session expired banner from query", async ({ page }) => {
    await page.goto("/login?reason=session_expired");
    await expect(
      page.getByRole("status").filter({ hasText: /session expired/i }),
    ).toBeVisible();
  });

  test("OIDC callback without code shows error state", async ({ page }) => {
    await page.goto("/auth/callback");
    await expect(page.getByText(/could not complete organization SSO/i)).toBeVisible();
    await expect(page.getByRole("main")).toContainText(/missing an authorization code/i);
  });
});
