// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login redirect safety", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("does not echo unsafe redirect targets in the auth-required banner", async ({ page }) => {
    await page.goto("/login");
    await page.evaluate(() => {
      window.history.replaceState(
        { usr: { reason: "auth_required", from: "//evil.com" } },
        "",
        "/login",
      );
    });
    await page.reload();
    await expect(
      page.getByRole("status").filter({ hasText: /sign in to access/i }),
    ).toBeVisible();
    await expect(page.getByText(/evil/i)).not.toBeVisible();
  });
});
