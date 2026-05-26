// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login violet accent build", () => {
  test.skip(
    process.env.LOGIN_ACCENT_EXPECT !== "violet",
    "Run against a preview built with VITE_LOGIN_ACCENT=violet",
  );

  test("applies the violet accent class on the login page", async ({ page }) => {
    await installAuthApiMocks(page);
    await page.goto("/login");
    await expect(page.locator(".login-page.login-accent-violet")).toBeVisible();
  });
});
