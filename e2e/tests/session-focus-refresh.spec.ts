// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Session focus refresh", () => {
  test("silently refreshes an expiring token when the tab regains focus", async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page, 480);

    await page.goto("/");
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();
    await expect(page.locator("[data-session-expiry-banner]")).not.toBeVisible();

    const tokenBefore = await page.evaluate(() => {
      const raw = sessionStorage.getItem("ragnarok-auth");
      return raw ? (JSON.parse(raw).state?.token as string) : null;
    });

    await page.evaluate(() => {
      window.dispatchEvent(new Event("focus"));
    });

    await expect
      .poll(async () => {
        const raw = await page.evaluate(() => sessionStorage.getItem("ragnarok-auth"));
        if (!raw) return null;
        return JSON.parse(raw).state?.token as string;
      })
      .not.toBe(tokenBefore);
  });
});
