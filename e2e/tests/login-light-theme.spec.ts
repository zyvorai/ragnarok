// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login light theme", () => {
  test("applies light page styling from persisted theme preference", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem(
        "ragnarok-theme",
        JSON.stringify({ state: { theme: "light" }, version: 0 }),
      );
    });
    await installAuthApiMocks(page);
    await page.goto("/login");
    await expect(page.locator(".login-page.login-page-light")).toBeVisible();
  });
});
