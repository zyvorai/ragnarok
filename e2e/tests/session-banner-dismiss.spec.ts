// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Session expiry banner", () => {
  test("dismisses the warning until the token expiry changes", async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page, 240);

    await page.goto("/");
    const banner = page.locator("[data-session-expiry-banner]");
    await expect(banner.getByText(/session expires in/i)).toBeVisible({ timeout: 10_000 });

    await banner.getByRole("button", { name: /dismiss/i }).click();
    await expect(banner).not.toBeVisible();
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();
  });
});
