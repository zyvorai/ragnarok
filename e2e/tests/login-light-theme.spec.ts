// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login light theme", () => {
  test("a stored light preference still renders the sign-in page", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem(
        "ragnarok-theme",
        JSON.stringify({ state: { theme: "light" }, version: 0 }),
      );
    });
    await installAuthApiMocks(page);
    await page.goto("/login");
    await expect(page.locator(".login-store-page")).toBeVisible();
  });
});
