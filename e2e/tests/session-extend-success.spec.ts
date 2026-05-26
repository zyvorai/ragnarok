// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Session extend success", () => {
  test("extends session and dismisses the expiry banner", async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page, 120);

    await page.goto("/");
    await expect(page.getByText(/session expires in/i)).toBeVisible({ timeout: 10_000 });

    const tokenBefore = await page.evaluate(() => {
      const raw = sessionStorage.getItem("ragnarok-auth");
      return raw ? (JSON.parse(raw).state?.token as string) : null;
    });

    await page.getByRole("button", { name: /stay signed in/i }).click();
    await expect(page.getByText(/session extended/i)).toBeVisible();
    await expect(page.getByText(/session expires in/i)).not.toBeVisible();

    const tokenAfter = await page.evaluate(() => {
      const raw = sessionStorage.getItem("ragnarok-auth");
      return raw ? (JSON.parse(raw).state?.token as string) : null;
    });
    expect(tokenAfter).toBeTruthy();
    expect(tokenAfter).not.toBe(tokenBefore);
  });
});
